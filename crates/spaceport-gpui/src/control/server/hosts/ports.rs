//! `ports`: the caller's workspace's listening ports, as the status bar
//! lists them, and this window's forwards of a saved SSH host's ports.
use super::{Place, Watches, socket, window_for};
use crate::{
    SpaceportWindow,
    browser::{PageOpened, WebUrl},
    control::protocol::{
        Caller, ErrorCode, Response,
        hosts::{FORWARD_WAIT_SECONDS, ForwardInfo, PortInfo, Ports, Reply},
    },
    listening_ports::{Daemon, Key, Link, Origin, PendingPage, Port, PortOpen},
    port_forward::{Forward, PortForwards, State},
};
use gpui::{App, Context, Window};
use spaceport_remote::Host;
use std::{num::NonZeroU16, rc::Rc, time::Duration};

/// `port` as `ports` lists it. A remote port has a local address once this
/// window tunnels to it, as clicking it does, or, when it answers on the
/// remote's localhost, forwards it by hand.
pub(super) fn port_info(
    port: &Port,
    origin: &Origin,
    forwards: &PortForwards,
    manual: &[&Forward],
) -> PortInfo {
    let local_url = match port.link(origin) {
        Some(Link::Page(url)) => Some(url.as_str().to_owned()),
        Some(Link::Tunnel(key)) => forwards
            .live_listed(&key)
            .map(|local| format!("http://127.0.0.1:{local}/"))
            // A manual forward dials the remote's localhost, which a server
            // bound to one other address never answers on.
            .or_else(|| {
                key.address
                    .is_none()
                    .then(|| forwarded(port, manual))
                    .flatten()
            }),
        None => forwarded(port, manual),
    };
    PortInfo {
        port: port.number,
        bind: port.address(),
        process: Some(port.process.clone()).filter(|process| !process.is_empty()),
        local_url,
    }
}

fn forwarded(port: &Port, forwards: &[&Forward]) -> Option<String> {
    forwards
        .iter()
        .find(|forward| forward.remote_port().get() == port.number)
        .and_then(|forward| forward.url())
        .map(|url| url.as_str().to_owned())
}

pub(super) fn forward_info(host: &str, forward: &Forward) -> ForwardInfo {
    let (state, reason) = match forward.state() {
        State::Starting => ("starting", None),
        State::Listening { .. } => ("listening", None),
        State::Ended(reason) => ("ended", Some(reason.clone())),
    };
    ForwardInfo {
        host: host.to_owned(),
        port: forward.remote_port().get(),
        state: state.to_owned(),
        local_url: forward.url().map(|url| url.as_str().to_owned()),
        reason,
    }
}

/// The saved SSH target of the place's host, which forwards are keyed by.
fn ssh_target<'a>(view: &'a SpaceportWindow, place: &Place) -> Option<&'a str> {
    view.endpoints
        .get(place.index)?
        .saved_ssh()
        .map(|(target, _)| target)
}

/// Whether the place's host is this machine, or a WSL distribution whose
/// ports this machine reaches as its own.
fn local(view: &SpaceportWindow, place: &Place) -> bool {
    view.endpoints
        .get(place.index)
        .and_then(|endpoint| Host::of(&endpoint.connection.target))
        .is_some_and(|host| matches!(host, Host::Local | Host::Wsl(_)))
}

fn forwards<'a>(view: &'a SpaceportWindow, place: &Place) -> Vec<&'a Forward> {
    ssh_target(view, place)
        .map(|target| view.port_forwards.for_host(target).collect())
        .unwrap_or_default()
}

pub(super) fn list(view: &SpaceportWindow, caller: &Caller) -> Response {
    let place = match Place::of(view, caller) {
        Ok(place) => place,
        Err(response) => return response,
    };
    let forwards = forwards(view, &place);
    let daemon = view
        .endpoints
        .get(place.index)
        .and_then(|endpoint| Daemon::of(&endpoint.connection.target));
    let listening: Vec<PortInfo> = daemon
        .as_ref()
        .and_then(|daemon| view.listening_ports.get(daemon, &place.workspace))
        .map(|listed| {
            listed
                .ports
                .iter()
                .map(|port| port_info(port, listed.origin, &view.port_forwards, &forwards))
                .collect()
        })
        .unwrap_or_default();
    let note = if !view.config.show_listening_ports {
        Some("Spaceport does not scan listening ports: show_listening_ports is off".to_owned())
    } else if daemon.is_none() {
        Some(format!("Spaceport cannot scan ports on {}", place.label))
    } else {
        None
    };
    let host = ssh_target(view, &place).unwrap_or(&place.label).to_owned();
    Response::Host {
        reply: Reply::Ports(Box::new(Ports {
            listening,
            forwards: forwards
                .iter()
                .map(|forward| forward_info(&host, forward))
                .collect(),
            host: place.label,
            workspace: place.workspace,
            note,
        })),
    }
}

/// The SSH target to forward `place`'s ports from, or why there is none.
fn forwarding_target<'a>(view: &'a SpaceportWindow, place: &Place) -> Result<&'a str, Response> {
    if let Some(target) = ssh_target(view, place) {
        return Ok(target);
    }
    let wsl = view.endpoints.get(place.index).is_some_and(|endpoint| {
        matches!(
            endpoint.connection.target,
            spaceport_client::ConnectTarget::Wsl { .. }
        )
    });
    Err(if wsl {
        Response::error(
            ErrorCode::InvalidRequest,
            format!(
                "WSL already forwards {}'s ports to this machine; open them at localhost",
                place.label
            ),
        )
    } else if local(view, place) {
        Response::error(
            ErrorCode::InvalidRequest,
            "Local ports need no forwarding; open them at localhost",
        )
    } else {
        Response::error(
            ErrorCode::Unsupported,
            format!(
                "Only a saved SSH host's ports can be forwarded, not {}'s",
                place.label
            ),
        )
    })
}

fn port_number(port: u16) -> Result<NonZeroU16, Response> {
    NonZeroU16::new(port).ok_or_else(|| Response::error(ErrorCode::InvalidRequest, "Invalid port"))
}

pub(super) fn forward(
    view: &mut SpaceportWindow,
    caller: &Caller,
    port: u16,
    cx: &mut Context<SpaceportWindow>,
) -> Response {
    let result = (|| {
        let place = Place::of(view, caller)?;
        let number = port_number(port)?;
        let target = forwarding_target(view, &place)?.to_owned();
        view.port_forwards
            .start(
                &Key::manual(&target, number),
                crate::port_forward::Origin::Manual,
            )
            .map_err(|error| Response::error(ErrorCode::Failed, error.to_string()))?;
        Ok(format!(
            "Forwarding port {port} of {}; `spaceport ports` shows its local address",
            place.label
        ))
    })();
    match result {
        Ok(message) => {
            cx.notify();
            Response::done(message)
        }
        Err(response) => response,
    }
}

pub(super) fn unforward(
    view: &mut SpaceportWindow,
    caller: &Caller,
    port: u16,
    cx: &mut Context<SpaceportWindow>,
) -> Response {
    let result = (|| {
        let place = Place::of(view, caller)?;
        let number = port_number(port)?;
        let target = forwarding_target(view, &place)?.to_owned();
        if !view.port_forwards.stop(&target, number) {
            return Err(Response::error(
                ErrorCode::NotFound,
                format!("Port {port} of {} is not forwarded", place.label),
            ));
        }
        Ok(format!("Stopped forwarding port {port} of {}", place.label))
    })();
    match result {
        Ok(message) => {
            cx.notify();
            Response::done(message)
        }
        Err(response) => response,
    }
}

/// What `ports open` does next: answered, or waiting for the page that opens
/// once the port's connection is up.
#[derive(Debug)]
pub(super) enum Opening {
    Answered(Response),
    Waiting {
        place: Place,
        connection: Connection,
    },
}

/// What a waiting page waits on: the SSH tunnel this window opens a remote
/// port through, as clicking it does, or a hand-started forward of it.
#[derive(Debug)]
pub(super) enum Connection {
    Tunnel(Rc<PendingPage>),
    Forward { target: String, port: NonZeroU16 },
}

fn opened(port: u16, place: &Place, how: PageOpened) -> Response {
    super::page_answer(how, || {
        format!("Opened port {port} in workspace {}", place.workspace)
    })
}

/// The answer to a port whose tunnel or forward never opened it.
fn unopened(port: u16, place: &Place) -> Response {
    Response::error(
        ErrorCode::Failed,
        format!("No tunnel or forward opened port {port} of {}", place.label),
    )
}

/// The answer to a port still connecting when its request stops waiting.
/// Only a forward reaches this: a tunnel's own SSH attempt is bounded first.
pub(super) fn still_connecting(port: u16, connection: &Connection) -> Response {
    let what = match connection {
        Connection::Tunnel(_) => "tunnel",
        Connection::Forward { .. } => "forward",
    };
    Response::error(
        ErrorCode::Timeout,
        format!("The {what} of port {port} is still connecting; try `spaceport ports` later"),
    )
}

pub(super) fn start_open(
    view: &mut SpaceportWindow,
    caller: &Caller,
    port: u16,
    window: &mut Window,
    cx: &mut Context<SpaceportWindow>,
) -> Result<Opening, Response> {
    let place = Place::of(view, caller)?;
    let number = port_number(port)?;
    // A listed port opens as clicking it in the status bar does, through a
    // tunnel when it is on a remote host.
    let link = view
        .endpoints
        .get(place.index)
        .and_then(|endpoint| Daemon::of(&endpoint.connection.target))
        .and_then(|daemon| {
            let listed = view.listening_ports.get(&daemon, &place.workspace)?;
            let port = listed.ports.iter().find(|listed| listed.number == port)?;
            port.link(listed.origin)
        });
    if let Some(link) = link {
        let opened = view.open_port_link(&place.endpoint, &place.workspace, &link, window, cx);
        return Ok(opening(port, place, number, opened));
    }
    if local(view, &place) {
        let url = WebUrl::try_from(format!("http://localhost:{port}/").as_str())
            .map_err(|error| Response::error(ErrorCode::InvalidUrl, error.to_string()))?;
        let how = view.open_workspace_page(&place.endpoint, &place.workspace, url, window, cx);
        return Ok(Opening::Answered(opened(port, &place, how)));
    }
    let target = forwarding_target(view, &place)?.to_owned();
    let key = Key::manual(&target, number);
    // A listed tunnel or attempt already holds this key; join it as a click
    // would rather than failing a hand-started start as a duplicate.
    if view.port_forwards.is_open_listed(&key) || view.port_forwards.is_opening_listed(&key) {
        let link = Link::Tunnel(key.clone());
        let opened = view.open_port_link(&place.endpoint, &place.workspace, &link, window, cx);
        return Ok(opening(port, place, number, opened));
    }
    let running = view
        .port_forwards
        .for_host(&target)
        .find(|forward| forward.remote_port() == number)
        .is_some_and(|forward| !matches!(forward.state(), State::Ended(_)));
    if !running {
        view.port_forwards
            .start(&key, crate::port_forward::Origin::Manual)
            .map_err(|error| Response::error(ErrorCode::Failed, error.to_string()))?;
        cx.notify();
    }
    Ok(Opening::Waiting {
        place,
        connection: Connection::Forward {
            target,
            port: number,
        },
    })
}

/// What a port's opened link leaves the request doing.
fn opening(port: u16, place: Place, number: NonZeroU16, open: PortOpen) -> Opening {
    match open {
        PortOpen::Opened(how) => Opening::Answered(opened(port, &place, how)),
        PortOpen::Tunnel(page) => Opening::Waiting {
            place,
            connection: Connection::Tunnel(page),
        },
        PortOpen::Forward(target) => Opening::Waiting {
            place,
            connection: Connection::Forward {
                target,
                port: number,
            },
        },
        PortOpen::Ended => Opening::Answered(unopened(port, &place)),
    }
}

/// Opens the forward's page once it listens: the answer then, or `None`
/// while SSH is still connecting.
fn open_forwarded(
    view: &mut SpaceportWindow,
    place: &Place,
    target: &str,
    port: NonZeroU16,
    window: &mut Window,
    cx: &mut Context<SpaceportWindow>,
) -> Option<Response> {
    let Some(forward) = view
        .port_forwards
        .for_host(target)
        .find(|forward| forward.remote_port() == port)
    else {
        return Some(Response::error(
            ErrorCode::Failed,
            format!("The forward of port {port} stopped"),
        ));
    };
    match forward.state() {
        State::Starting => None,
        State::Ended(reason) => Some(Response::error(
            ErrorCode::Failed,
            format!("Port {port} forward ended: {reason}"),
        )),
        State::Listening { .. } => {
            if view
                .port_forwards
                .local_port(&Key::manual(target, port))
                .is_none()
            {
                return Some(unopened(port.get(), place));
            }
            let url = forward.url()?;
            let how = view.open_workspace_page(&place.endpoint, &place.workspace, url, window, cx);
            Some(opened(port.get(), place, how))
        }
    }
}

/// Opens the page once the port's connection is up: the answer then, or
/// `None` while it still connects.
pub(super) fn wait_open(
    view: &mut SpaceportWindow,
    place: &Place,
    connection: &Connection,
    window: &mut Window,
    cx: &mut Context<SpaceportWindow>,
) -> Option<Response> {
    match connection {
        Connection::Tunnel(page) => match page.result() {
            Some(how) => Some(opened(page.port(), place, how)),
            None if view.waiting_for_page(page) => None,
            None => Some(unopened(page.port(), place)),
        },
        Connection::Forward { target, port } => {
            open_forwarded(view, place, target, *port, window, cx)
        }
    }
}

pub(super) fn open(
    caller: Caller,
    port: u16,
    incoming: socket::Incoming,
    watches: &mut Watches,
    cx: &mut App,
) {
    let handle = match window_for(&caller, cx) {
        Ok(handle) => handle,
        Err(response) => return incoming.respond(response),
    };
    let started = handle
        .update(cx, |view, window, cx| {
            start_open(view, &caller, port, window, cx)
        })
        .unwrap_or_else(|_| Err(Response::error(ErrorCode::NoWindow, "The window closed")));
    let (place, connection) = match started {
        Ok(Opening::Waiting { place, connection }) => (place, connection),
        Ok(Opening::Answered(response)) | Err(response) => return incoming.respond(response),
    };
    let expired = still_connecting(port, &connection);
    watches.add(
        incoming,
        Duration::from_secs(FORWARD_WAIT_SECONDS),
        move |cx| {
            handle
                .update(cx, |view, window, cx| {
                    wait_open(view, &place, &connection, window, cx)
                })
                .unwrap_or_else(|_| Some(Response::error(ErrorCode::NoWindow, "The window closed")))
        },
        expired,
        cx,
    );
}
