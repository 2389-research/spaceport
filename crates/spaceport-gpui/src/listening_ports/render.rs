// ABOUTME: Renders listening ports and opens their local or tunneled pages.
// ABOUTME: Applies tunnel results only for the originating click attempt.
//! Drawing a workspace's listening ports: a globe and `:3000 :5173` after
//! it, each number opening its page with the system URL handler.

use super::{
    Link, Port,
    tunnel::{self, Key},
};
use crate::{
    browser::{PageOpened, WebUrl},
    config::Theme,
    i18n::{Localize, fl},
    port_forward::{Origin, PortForwards, Reuse},
    window::{Flash, SpaceportWindow},
};
use gpui::{prelude::*, *};
use spaceport_backend::TerminalId;
use std::{
    cell::Cell,
    fmt,
    rc::{Rc, Weak},
};

/// Where a chip's click opens its port, and what names the chip.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Place {
    /// A Herdr workspace of `endpoint`: the endpoint's browser view opens the
    /// page, at the port the scan found or through the tunnel it dials.
    Workspace { endpoint: String, workspace: String },
    /// One herdr-core terminal, which belongs to no endpoint's workspace: it
    /// runs on this computer, so the system handler opens its pages.
    Terminal(TerminalId),
}

impl Place {
    /// The workspace an endpoint's Herdr pane belongs to.
    pub(crate) fn workspace(endpoint: &str, workspace: &str) -> Self {
        Self::Workspace {
            endpoint: endpoint.to_owned(),
            workspace: workspace.to_owned(),
        }
    }

    /// One herdr-core terminal's own programs.
    pub(crate) fn terminal(terminal: &TerminalId) -> Self {
        Self::Terminal(terminal.clone())
    }

    /// The selector of the chip for `number`, unique in a window.
    fn chip(&self, number: u16) -> SharedString {
        format!("port-{self}-{number}").into()
    }

    /// Whether a click on `link` opens anything here. A core terminal's ports
    /// are this computer's own, so no tunnel ever names one.
    fn opens(&self, link: &Link) -> bool {
        match self {
            Self::Workspace { .. } => true,
            Self::Terminal(_) => matches!(link, Link::Page(_)),
        }
    }

    /// Opens `link` as a click does.
    fn open(
        &self,
        this: &mut SpaceportWindow,
        link: &Link,
        window: &mut Window,
        cx: &mut Context<SpaceportWindow>,
    ) {
        match (self, link) {
            (
                Self::Workspace {
                    endpoint,
                    workspace,
                },
                link,
            ) => {
                this.open_port_link(endpoint, workspace, link, window, cx);
            }
            (Self::Terminal(_), Link::Page(url)) => cx.open_url(url.as_str()),
            (Self::Terminal(_), Link::Tunnel(_)) => {}
        }
    }
}

impl fmt::Display for Place {
    /// The name a selector carries: the endpoint and workspace a Herdr port
    /// belongs to, or the core terminal's own address.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Workspace {
                endpoint,
                workspace,
            } => write!(f, "{endpoint}-{workspace}"),
            Self::Terminal(terminal) => write!(f, "core-{terminal}"),
        }
    }
}

/// A childless tunnel for the test executor. Its local port stays live until closed.
#[cfg(test)]
pub(crate) struct ScriptedTunnel(pub Option<u16>);

#[cfg(test)]
impl Global for ScriptedTunnel {}

const GAP: f32 = 6.;

impl SpaceportWindow {
    /// The focused workspace's ports in the status bar; nothing while hidden
    /// or while it listens on none.
    pub(crate) fn render_listening_ports(&self, cx: &mut Context<Self>) -> Option<Stateful<Div>> {
        let (endpoint, workspace, listed) = self.focused_listening_ports()?;
        Some(
            div()
                .id("listening-ports")
                .debug_selector(|| "listening-ports".into())
                .role(Role::Group)
                .aria_label(fl!("listening-ports-label"))
                .flex()
                .flex_none()
                .items_center()
                .h_full()
                .px(px(6.))
                .child(chips(
                    listed,
                    Place::workspace(endpoint, workspace),
                    &self.port_forwards,
                    &self.theme,
                    14.,
                    cx,
                )),
        )
    }

    /// The focused workspace's ports, with the endpoint and workspace a
    /// click opens them in; None while hidden or while it listens on none.
    pub(crate) fn focused_listening_ports(&self) -> Option<(&str, &str, super::Listed<'_>)> {
        if !self.config.show_listening_ports {
            return None;
        }
        let endpoint = self.endpoints.get(self.selected_endpoint)?;
        let workspace = self
            .live
            .snapshot
            .as_ref()?
            .focused_workspace_id
            .as_deref()?;
        let daemon = super::Daemon::of(&endpoint.connection.target)?;
        let listed = self.listening_ports.get(&daemon, workspace)?;
        Some((endpoint.id.as_str(), workspace, listed))
    }

    /// Opens a port's page with the system handler, through a tunnel
    /// when the port is on a remote host.
    pub(crate) fn open_port_link(
        &mut self,
        endpoint: &str,
        workspace: &str,
        link: &Link,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> PortOpen {
        match link {
            Link::Page(url) => PortOpen::Opened(self.open_workspace_page(
                endpoint,
                workspace,
                url.clone(),
                window,
                cx,
            )),
            Link::Tunnel(key) => {
                self.open_tunneled_page(endpoint, workspace, key.clone(), window, cx)
            }
        }
    }

    /// Only the callback for this attempt opens pages. A watch reads the
    /// result for its own destination, even if the tunnel has since closed.
    pub(crate) fn waiting_for_page(&self, page: &Rc<PendingPage>) -> bool {
        self.port_forwards.attempt_listed(&page.key).is_some()
            && self
                .listening_ports
                .opening
                .get(&page.key)
                .is_some_and(|pages| {
                    pages
                        .iter()
                        .any(|waiting| waiting.as_ptr() == Rc::as_ptr(page))
                })
    }
}

/// The callback owns the original click. Other destinations participate only
/// while their requests still hold a page; duplicate requests share its result.
#[derive(Debug)]
pub(crate) struct PendingPage {
    key: Key,
    endpoint: String,
    workspace: String,
    result: Cell<Option<PageOpened>>,
}

impl PendingPage {
    pub(crate) fn port(&self) -> u16 {
        self.key.port
    }

    pub(crate) fn result(&self) -> Option<PageOpened> {
        self.result.get()
    }

    fn join(pages: &mut Vec<Weak<Self>>, key: Key, endpoint: &str, workspace: &str) -> Rc<Self> {
        pages.retain(|page| page.strong_count() > 0);
        if let Some(page) = pages
            .iter()
            .filter_map(Weak::upgrade)
            .find(|page| page.endpoint == endpoint && page.workspace == workspace)
        {
            return page;
        }
        let page = Rc::new(Self {
            key,
            endpoint: endpoint.to_owned(),
            workspace: workspace.to_owned(),
            result: Cell::new(None),
        });
        pages.push(Rc::downgrade(&page));
        page
    }
}

/// What opening a port's link did, as `ports open` reports it.
#[derive(Debug)]
pub(crate) enum PortOpen {
    Opened(PageOpened),
    Tunnel(Rc<PendingPage>),
    Forward(String),
    Ended,
}

/// A globe and one clickable number per port. `place` is where a click opens
/// it: a Herdr workspace of an endpoint, or one herdr-core terminal. A port
/// reached through an open SSH tunnel also gets a small close button that shuts
/// that tunnel.
pub(crate) fn chips(
    listed: super::Listed<'_>,
    place: Place,
    forwards: &PortForwards,
    theme: &Theme,
    glyph: f32,
    cx: &mut Context<SpaceportWindow>,
) -> Div {
    let (muted, foreground, surface) = (theme.muted, theme.foreground, theme.surface);
    div()
        .flex()
        .items_center()
        .gap(px(GAP))
        .overflow_hidden()
        .child(
            svg()
                .path("icons/globe.svg")
                .size(px(glyph))
                .flex_none()
                .text_color(rgb(muted)),
        )
        .children(listed.ports.iter().map(|port| {
            let link = port.link(listed.origin);
            let hint = SharedString::from(hint(port, link.as_ref()));
            let id = place.chip(port.number);
            let chip = div()
                .id(id.clone())
                .debug_selector(|| id.to_string())
                .flex_none()
                .text_color(rgb(muted))
                .child(format!(":{}", port.number))
                .tooltip(move |_, cx| {
                    cx.new(|_| crate::hint::Hint {
                        text: hint.clone(),
                        foreground,
                        surface,
                    })
                    .into()
                });
            let Some(link) = link.filter(|link| place.opens(link)) else {
                return div().flex_none().child(chip);
            };
            // Only a workspace's port is reached through a tunnel, so only its
            // chip carries the button that shuts one.
            let close = match &link {
                Link::Tunnel(key) if forwards.is_open_listed(key) => Some(close_button(
                    format!("port-close-{place}-{}", key.port).into(),
                    key,
                    glyph,
                    theme,
                    cx,
                )),
                _ => None,
            };
            let place = place.clone();
            let chip = chip
                .cursor_pointer()
                .hover(|style| style.text_color(rgb(foreground)).underline())
                .on_click(cx.listener(move |this, _, window, cx| {
                    cx.stop_propagation();
                    place.open(this, &link, window, cx);
                }));
            div()
                .flex()
                .flex_none()
                .items_center()
                .gap(px(2.))
                .child(chip)
                .children(close)
        }))
}

/// The small `x` after a port whose SSH tunnel is open; clicking it closes
/// the tunnel, which frees its local port. `id` is unique per place it shows.
pub(crate) fn close_button(
    id: SharedString,
    key: &Key,
    glyph: f32,
    theme: &Theme,
    cx: &mut Context<SpaceportWindow>,
) -> Stateful<Div> {
    let (muted, foreground, surface) = (theme.muted, theme.foreground, theme.surface);
    let hint = SharedString::from(fl!(
        "listening-ports-close-tunnel",
        target = key.target.clone(),
        port = key.port.to_string()
    ));
    let key = key.clone();
    div()
        .id(id.clone())
        .debug_selector(|| id.to_string())
        .flex_none()
        .cursor_pointer()
        .child(
            svg()
                .path("icons/close.svg")
                .size(px((glyph * 0.8).round()))
                .text_color(rgb(muted)),
        )
        .hover(|style| style.bg(rgb(surface)))
        .tooltip(move |_, cx| {
            cx.new(|_| crate::hint::Hint {
                text: hint.clone(),
                foreground,
                surface,
            })
            .into()
        })
        .on_click(cx.listener(move |this, _, _, cx| {
            cx.stop_propagation();
            if this.port_forwards.close_listed(&key) {
                this.listening_ports.opening.remove(&key);
                this.show_flash(
                    Flash::success(fl!(
                        "listening-ports-tunnel-closed",
                        port = key.port.to_string()
                    )),
                    cx,
                );
                cx.notify();
            }
        }))
}

/// The hand-started forward that already reaches `key`, if one runs. Such a
/// forward dials the remote's localhost, which a server bound to one other
/// address never answers on, so only a key without an address has one.
pub(super) fn forwarded(forwards: &PortForwards, key: &Key) -> Option<Reuse> {
    key.address
        .is_none()
        .then(|| forwards.reuse(&key.target, key.port))
        .flatten()
}

/// `node listening on *:3000` over what clicking does.
pub(super) fn hint(port: &Port, link: Option<&Link>) -> String {
    let listening = match port.process.as_str() {
        "" => fl!(
            "listening-ports-unnamed-listening",
            address = port.address()
        ),
        process => fl!(
            "listening-ports-listening",
            process = process,
            address = port.address()
        ),
    };
    let action = match link {
        Some(Link::Page(url)) => fl!("listening-ports-open", url = url.as_str()),
        Some(Link::Tunnel(key)) => fl!("listening-ports-open-tunnel", target = key.target.clone()),
        None => fl!("listening-ports-unreachable"),
    };
    format!("{listening}\n{action}")
}

impl SpaceportWindow {
    /// Opens a remote port through an SSH tunnel: an existing
    /// one at once, otherwise a new one started on the background executor,
    /// since SSH may take seconds to connect. The page opens once the tunnel
    /// accepts; a window closed meanwhile drops, and so kills, the tunnel.
    /// A port this window already forwards by hand opens through that
    /// forward instead of a second SSH child.
    pub(crate) fn open_tunneled_page(
        &mut self,
        endpoint: &str,
        workspace: &str,
        key: Key,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> PortOpen {
        #[cfg(test)]
        let scripted = cx.try_global::<ScriptedTunnel>().map(|script| script.0);
        #[cfg(test)]
        if let Some(Some(local)) = scripted
            && self.port_forwards.is_open_listed(&key)
        {
            return self.open_local_port(endpoint, workspace, local, window, cx);
        }
        if let Some(local) = self.port_forwards.local_listed(&key) {
            return self.open_local_port(endpoint, workspace, local, window, cx);
        }
        match forwarded(&self.port_forwards, &key) {
            Some(Reuse::Listening { local_port }) => {
                return self.open_local_port(endpoint, workspace, local_port, window, cx);
            }
            Some(Reuse::Starting) => {
                self.show_flash(Flash::warning(fl!("listening-ports-tunnel-opening")), cx);
                return PortOpen::Forward(key.target);
            }
            None => {}
        }
        let preferred = match self.port_forwards.start(&key, Origin::Listed) {
            Ok(started) => started.preferred(),
            Err(_) => {
                // The attempt this click found already running opens the page;
                // a window already opening as many tunnels as it may opens none.
                self.show_flash(Flash::warning(fl!("listening-ports-tunnel-opening")), cx);
                return match self.listening_ports.opening.get_mut(&key) {
                    Some(pages) if self.port_forwards.attempt_listed(&key).is_some() => {
                        PortOpen::Tunnel(PendingPage::join(pages, key, endpoint, workspace))
                    }
                    _ => PortOpen::Ended,
                };
            }
        };
        let mut pages = Vec::new();
        let waiting = PendingPage::join(&mut pages, key.clone(), endpoint, workspace);
        self.listening_ports.opening.insert(key.clone(), pages);
        let attempt = self.port_forwards.attempt_listed(&key).unwrap_or_default();
        let worker_attempt = attempt.clone();
        let task = cx.background_executor().spawn(async move {
            #[cfg(test)]
            if let Some(local) = scripted {
                return local
                    .map(|local| tunnel::Tunnel::new(&worker_attempt, local))
                    .ok_or_else(|| tunnel::Error::Timeout.into());
            }
            tunnel::open(&key, preferred, &worker_attempt)
        });
        let original = waiting.clone();
        cx.spawn_in(window, async move |this, cx| {
            let result = task.await;
            let _ = this.update_in(cx, |this, window, cx| {
                this.finish_tunneled_pages(&original, &attempt, result, window, cx);
            });
        })
        .detach();
        PortOpen::Tunnel(waiting)
    }

    fn finish_tunneled_pages(
        &mut self,
        original: &Rc<PendingPage>,
        attempt: &tunnel::Attempt,
        result: crate::Result<tunnel::Tunnel>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let key = &original.key;
        // A late callback must not take the replacement attempt's pages.
        let Some(first) = self
            .listening_ports
            .opening
            .get(key)
            .and_then(|pages| pages.first())
        else {
            return;
        };
        if first.as_ptr() != Rc::as_ptr(original) {
            return;
        }
        let pages = self.listening_ports.opening.remove(key).unwrap_or_default();
        match result {
            Ok(tunnel) => {
                let Some(local) = self.port_forwards.finish_listed(key, attempt, tunnel) else {
                    return;
                };
                for page in pages.iter().filter_map(Weak::upgrade) {
                    if let PortOpen::Opened(how) =
                        self.open_local_port(&page.endpoint, &page.workspace, local, window, cx)
                    {
                        page.result.set(Some(how));
                    }
                }
            }
            Err(error) => {
                if self.port_forwards.fail_listed(key, attempt) {
                    self.show_flash(
                        Flash::warning(fl!(
                            "listening-ports-open-failed",
                            port = key.port.to_string(),
                            error = error.localize()
                        )),
                        cx,
                    );
                }
            }
        }
    }

    /// Opens the page of a port this window reaches at `local`, the loopback
    /// port a tunnel or forward holds open.
    fn open_local_port(
        &mut self,
        endpoint: &str,
        workspace: &str,
        local: u16,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> PortOpen {
        match WebUrl::try_from(format!("http://127.0.0.1:{local}/").as_str()) {
            Ok(url) => {
                PortOpen::Opened(self.open_workspace_page(endpoint, workspace, url, window, cx))
            }
            Err(error) => {
                self.show_flash(Flash::warning(error.to_string()), cx);
                PortOpen::Ended
            }
        }
    }
}
