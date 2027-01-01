// ABOUTME: Renders connection guidance and controls along the window's foot.
// ABOUTME: Shows Core fallback status only during an enabled Core session.
//! The status bar along the window's foot. `[status_bar]` chooses which of
//! its items show and how compactly, so a crowded bar can give room back.
// i18n: migrated

use super::SpaceportWindow;
use crate::direction::Logical;
use crate::i18n::{Localize, fl};
use crate::{
    APP_VERSION,
    config::status_bar::{AwakeScope, Button},
    controls::Command,
    state::ConnectionStatus,
};
use gpui::{prelude::*, *};
use std::time::Duration;

/// The status bar's 24-unit SVG icons pad their artwork, so they are drawn at
/// this size to look as large as the 12px ring of the report-issue button.
const STATUS_GLYPH: f32 = 16.;

/// The widest the focused agent's model gets, so a long name cannot crowd out
/// what follows it.
const MODEL_WIDTH: f32 = 160.;

impl SpaceportWindow {
    pub(super) fn expire_status_notices(&mut self, now: std::time::Instant) -> bool {
        let changed = self.notices.expire(now) | self.live.notices.expire(now);
        for endpoint in &mut self.endpoints {
            endpoint.live_mut().notices.expire(now);
        }
        changed
    }

    /// The bar's height, which grows with the UI font.
    pub(super) fn status_bar_height(&self) -> f32 {
        (self.config.ui.size * 1.5 + 4.).max(22.)
    }

    #[allow(clippy::too_many_lines, reason = "2026-11-27 baseline: 126 lines")]
    pub(super) fn render_status_bar(&self, cx: &mut Context<Self>) -> Stateful<Div> {
        // One instant for the whole bar: a notice's deadline is compared with
        // the moment this frame is drawn, never a second reading mid-render.
        let now = std::time::Instant::now();
        let status = if self.core_enabled() && self.live.missing_installation {
            Some(core_fallback_status(
                self.core_terminals.hub.backend().is_some(),
            ))
        } else {
            (!matches!(self.live.status, ConnectionStatus::Connected)
                || self.notices.is_some_at(now)
                || self.live.notices.is_some_at(now))
            .then(|| crate::state::status_text(&self.live, self.notices.text_at(now), now))
        };
        let show_dot = !self.live.status.is_connected();
        // A window notice answers a gesture just made, so it shows even while a
        // Rex surface fills the window; otherwise the pane status keeps the bar.
        #[cfg(any(target_os = "macos", target_os = "linux", test))]
        let (status, show_dot) =
            match crate::rex::Monitor::try_current(cx).filter(|m| m.shows(self.window_id)) {
                Some(m) if !self.notices.is_some_at(now) => {
                    (Some(m.pane_status(self.window_id, cx)), false)
                }
                _ => (status, show_dot),
            };
        #[cfg(all(target_os = "macos", feature = "rex-terminal-preview"))]
        let (status, show_dot) = match &self.rex_terminal {
            Some(pane) => (Some(pane.active.status(cx)), false),
            None => (status, show_dot),
        };
        let items = self.config.status_bar;
        let height = px(self.status_bar_height());
        div()
            .id("connection-status")
            .debug_selector(|| "connection-status".into())
            .role(Role::Status)
            .aria_label(fl!("status-bar-label"))
            .relative()
            .row()
            .flex_none()
            .h(height)
            .overflow_hidden()
            .items_center()
            .gap(px(6.))
            .px_3()
            .bg(self.fill().panel(self.theme.surface))
            .text_color(rgb(self.theme.foreground))
            .children(self.render_agent_model(cx))
            .when_some(
                self.prefix_armed
                    .then(|| self.keymap().prefix_label())
                    .flatten(),
                |bar, prefix| {
                    bar.child(
                        div()
                            .debug_selector(|| "prefix-armed".into())
                            .flex_none()
                            .px(px(6.))
                            .rounded(px(crate::config::corners::SMALL))
                            .bg(rgb(self.theme.active))
                            .child(prefix),
                    )
                },
            )
            // The mode has no control on screen, so it says how it works.
            .when(self.resize_mode, |bar| {
                bar.child(
                    div()
                        .debug_selector(|| "resize-mode".into())
                        .flex_none()
                        .px(px(6.))
                        .rounded(px(crate::config::corners::SMALL))
                        .bg(rgb(self.theme.active))
                        .child(fl!("status-bar-resize")),
                )
                .child(
                    div()
                        .flex_none()
                        .text_color(rgb(self.theme.muted))
                        .child(fl!("status-bar-resize-keys")),
                )
            })
            .when(show_dot, |bar| bar.child(self.connection_dot()))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .when_some(status, |row, status| {
                        row.child(
                            div()
                                .id("connection-message")
                                .debug_selector(|| "connection-message".into())
                                .role(Role::Label)
                                .aria_value(status.clone())
                                .child(status),
                        )
                    }),
            )
            .when(!self.rex_visible(cx), |bar| {
                bar.children(self.render_listening_ports(cx))
                    .children(self.render_network_quality(cx))
            })
            .children(self.caffeine_button(items.keep_awake, cx))
            .when(items.theme.shown(), |bar| {
                bar.child(
                    self.status_button(
                        "status-theme",
                        glyph("icons/theme.svg", self.theme.foreground),
                        fl!("status-bar-theme"),
                        items.theme,
                    )
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.command(Command::Themes, window, cx);
                    })),
                )
            })
            .when(items.shortcuts.shown(), |bar| {
                bar.child(
                    self.status_button(
                        "status-keybinds",
                        glyph("icons/keyboard.svg", self.theme.foreground),
                        fl!("status-bar-shortcuts"),
                        items.shortcuts,
                    )
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.open_keybinds(window, cx);
                    })),
                )
            })
            .when(items.report_issue.shown(), |bar| {
                bar.child(
                    self.status_button(
                        "report-issue",
                        self.issue_ring(),
                        fl!("status-bar-report-issue"),
                        items.report_issue,
                    )
                    .on_click(cx.listener(|this, _, _, cx| this.open_report_issue(cx))),
                )
            })
            .child(version(&self.theme))
    }

    /// The focused agent's model, from the `model` and `effort` tokens its
    /// integration reports. For Claude, clicking it opens Claude's own model
    /// picker; other agents show the model only.
    fn render_agent_model(&self, cx: &mut Context<Self>) -> Option<Stateful<Div>> {
        if self.rex_visible(cx) {
            return None;
        }
        let agent = self.focused_agent()?;
        let label = model_label(agent)?;
        let picker = has_model_picker(agent);
        let segment = div()
            .id("agent-model")
            .debug_selector(|| "agent-model".into())
            .map(|segment| {
                // A label's name is its value, a button's its label.
                let spoken = fl!("status-bar-model", model = label.as_str());
                if picker {
                    self.chrome_stop(
                        crate::window::chrome_focus::Region::StatusBar,
                        segment.role(Role::Button).aria_label(spoken),
                    )
                } else {
                    segment.role(Role::Label).aria_value(spoken)
                }
            })
            .flex_none()
            .max_w(px(MODEL_WIDTH))
            .truncate()
            .px(px(6.))
            .rounded(px(crate::config::corners::CONTROL))
            .text_color(rgb(self.theme.muted))
            .child(label);
        if !picker {
            return Some(segment);
        }
        Some(
            segment
                .cursor_pointer()
                .hover(|s| s.bg(rgb(self.theme.active)))
                .tooltip(self.hint(fl!("status-bar-change-model")))
                .on_click(cx.listener(|this, _, _, cx| this.open_agent_model_picker(cx))),
        )
    }

    fn focused_agent(&self) -> Option<&spaceport_client::protocol::ClientShellAgent> {
        let snapshot = self.live.snapshot.as_ref()?;
        snapshot.agents.iter().find(|agent| agent.focused)
    }

    /// Types `/model` into the focused agent and focuses its pane, so the
    /// agent's own picker, with its full list and effort control, takes over.
    fn open_agent_model_picker(&mut self, cx: &mut Context<Self>) {
        if self.rex_visible(cx) {
            return;
        }
        let Some(pane) = self
            .focused_agent()
            .filter(|agent| has_model_picker(agent))
            .map(|agent| agent.pane_id.clone())
        else {
            return;
        };
        let Some(boot) = self.live.snapshot.as_ref().map(|s| s.boot_id.clone()) else {
            return;
        };
        let Some(endpoint) = self.selected_endpoint() else {
            return;
        };
        let endpoint_id = endpoint.id.clone();
        let typed = endpoint
            .connection
            .handle
            .as_ref()
            .ok_or(crate::Error::NotConnected)
            .and_then(|handle| Ok(handle.send_input(&boot, &pane, model_picker_input())?));
        if let Err(error) = typed {
            tracing::warn!(%error, "Could not open the agent's model picker");
            return;
        }
        self.navigate_endpoint(&endpoint_id, crate::NavigationTarget::Pane(&pane), cx);
    }

    fn connection_dot(&self) -> AnyElement {
        if matches!(self.live.status, ConnectionStatus::StartingDaemon) {
            div()
                .size(px(8.))
                .flex_none()
                .rounded_full()
                .bg(rgb(self.theme.ink(self.theme.palette[3])))
                .with_animation(
                    "daemon-starting-loader",
                    Animation::new(crate::motion::duration(Duration::from_secs(1))).repeat(),
                    |dot, delta| dot.opacity(0.3 + 0.7 * (delta * std::f32::consts::PI).sin()),
                )
                .into_any_element()
        } else {
            div()
                .size(px(6.))
                .flex_none()
                .rounded_full()
                .bg(rgb(self.theme.ink(self.theme.palette[1])))
                .into_any_element()
        }
    }

    /// Lets an `UntilAgentsFinish` hold go once no window's agents work.
    pub(crate) fn observe_agent_work(&self, window: &Window, cx: &mut Context<Self>) {
        let endpoints = self
            .endpoints
            .iter()
            .filter(|endpoint| endpoint.enabled())
            .map(|endpoint| {
                let snapshot = endpoint
                    .live()
                    .snapshot
                    .as_deref()
                    .filter(|_| endpoint.live().status.is_connected());
                (endpoint.id.as_str(), crate::caffeine::Work::of(snapshot))
            });
        let report = Self::caffeine_report(cx);
        crate::caffeine::observe(window.window_handle().window_id(), endpoints, cx, report);
    }

    /// Shows a keep-awake failure in this window, if it is still open.
    fn caffeine_report(cx: &Context<Self>) -> impl FnOnce(crate::Error, &mut App) + 'static {
        let view = cx.entity().downgrade();
        move |error, cx| {
            let flash = super::Flash::warning(error.localize());
            let _ = view.update(cx, |this, cx| this.show_flash(flash, cx));
        }
    }

    /// Hidden by `keep_awake = false` only while off: the cup is the one
    /// way to let the display sleep again. A click holds until clicked again;
    /// a right-click holds until every agent finishes.
    fn caffeine_button(&self, shown: bool, cx: &mut Context<Self>) -> Option<Stateful<Div>> {
        use crate::caffeine::{Cup, Mode};
        let cup = crate::caffeine::cup(cx);
        if !shown && cup == Cup::Off {
            return None;
        }
        let (icon, color) = match cup {
            Cup::On(_) => ("icons/coffee-full.svg", self.theme.primary()),
            Cup::Pending => ("icons/coffee.svg", self.theme.muted),
            Cup::Off => ("icons/coffee.svg", self.theme.foreground),
        };
        let button = div()
            .id("status-caffeine")
            .debug_selector(|| "status-caffeine".into())
            .role(Role::Switch)
            .map(|control| {
                self.chrome_stop(crate::window::chrome_focus::Region::StatusBar, control)
            })
            .aria_label(match crate::caffeine::scope(cx) {
                AwakeScope::Display => fl!("status-bar-awake-display"),
                AwakeScope::System => fl!("status-bar-awake-system"),
            })
            .aria_toggled(match cup {
                Cup::On(_) => Toggled::True,
                Cup::Pending => Toggled::Mixed,
                Cup::Off => Toggled::False,
            })
            .when(cup == Cup::On(Mode::UntilAgentsFinish), |button| {
                button.aria_description(fl!("status-bar-awake-until-agents"))
            })
            .flex_none()
            .row()
            .items_center()
            .px_2()
            .h_full()
            .cursor_pointer()
            .hover(|s| s.bg(rgb(self.theme.active)))
            .child(div().relative().row().child(glyph(icon, color)).when(
                cup == Cup::On(Mode::UntilAgentsFinish),
                // The dot marks a hold that ends on its own.
                |cup| {
                    cup.child(
                        div()
                            .id("status-caffeine-until-agents")
                            .debug_selector(|| "status-caffeine-until-agents".into())
                            .absolute()
                            .inset_e(px(-1.))
                            .bottom(px(0.))
                            .size(px(6.))
                            .rounded_full()
                            .border_1()
                            .border_color(rgb(self.theme.surface))
                            .bg(rgb(color)),
                    )
                },
            ))
            .tooltip(self.hint(match (cup, crate::caffeine::scope(cx)) {
                (Cup::On(Mode::UntilAgentsFinish), AwakeScope::Display) => {
                    fl!("status-bar-awake-display-until-agents")
                }
                (Cup::On(Mode::UntilAgentsFinish), AwakeScope::System) => {
                    fl!("status-bar-awake-system-until-agents")
                }
                (Cup::On(Mode::Indefinite), AwakeScope::Display) => {
                    fl!("status-bar-awake-display-on")
                }
                (Cup::On(Mode::Indefinite), AwakeScope::System) => {
                    fl!("status-bar-awake-system-on")
                }
                (Cup::Off | Cup::Pending, AwakeScope::Display) => {
                    fl!("status-bar-awake-display-off")
                }
                (Cup::Off | Cup::Pending, AwakeScope::System) => {
                    fl!("status-bar-awake-system-off")
                }
            }))
            .on_click(cx.listener(|_, _, _, cx| {
                let report = Self::caffeine_report(cx);
                crate::caffeine::toggle(cx, report);
            }))
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(|_, _, _, cx| {
                    cx.stop_propagation();
                    let report = Self::caffeine_report(cx);
                    crate::caffeine::toggle_until_agents_finish(cx, report);
                }),
            );
        Some(button)
    }

    /// The report-issue button's ring, drawn rather than an SVG.
    fn issue_ring(&self) -> AnyElement {
        div()
            .size(px(12.))
            .flex_none()
            .row()
            .items_center()
            .justify_center()
            .rounded_full()
            .border_1()
            .border_color(rgb(self.theme.foreground))
            .child(
                div()
                    .size(px(3.))
                    .rounded_full()
                    .bg(rgb(self.theme.foreground)),
            )
            .into_any_element()
    }

    /// A button with its name beside the icon, or the icon alone with the
    /// name in a tooltip. Labelled buttons yield their text to a crowded bar.
    fn status_button(
        &self,
        id: &'static str,
        icon: impl IntoElement,
        label: String,
        style: Button,
    ) -> Stateful<Div> {
        let label = SharedString::from(label);
        let button = div()
            .id(id)
            .debug_selector(move || id.into())
            .role(Role::Button)
            .aria_label(label.clone())
            .map(|control| {
                self.chrome_stop(crate::window::chrome_focus::Region::StatusBar, control)
            })
            .row()
            .items_center()
            .gap(px(5.))
            .px_2()
            .cursor_pointer()
            .hover(|s| s.bg(rgb(self.theme.active)))
            .child(icon);
        match style {
            Button::Label => button
                .flex_shrink_1()
                .min_w(px(33.))
                .child(div().min_w_0().truncate().child(label)),
            Button::Icon | Button::Hidden => button.flex_none().h_full().tooltip(self.hint(label)),
        }
    }

    fn hint(
        &self,
        text: impl Into<SharedString>,
    ) -> impl Fn(&mut Window, &mut App) -> AnyView + 'static {
        let text = text.into();
        let (foreground, surface) = (self.theme.foreground, self.theme.surface);
        move |_, cx| {
            cx.new(|_| crate::hint::Hint {
                text: text.clone(),
                foreground,
                surface,
            })
            .into()
        }
    }
}

pub(super) fn core_fallback_status(ready: bool) -> String {
    if ready {
        fl!("status-bar-core-connected")
    } else {
        fl!("status-bar-core-not-connected")
    }
}

/// The agent's reported model, followed by its effort level when one is
/// reported too, or `None` when no model is reported.
pub(super) fn model_label(agent: &spaceport_client::protocol::ClientShellAgent) -> Option<String> {
    let token = |key: &str| {
        agent
            .tokens
            .iter()
            .find(|(name, _)| name == key)
            .map(|(_, value)| value.as_str())
    };
    let model = token("model")?;
    Some(match token("effort") {
        Some(effort) => format!("{model} \u{b7} {effort}"),
        None => model.to_owned(),
    })
}

/// Whether typing `/model` in the agent opens its model picker. Only Claude's
/// is known; in another agent the text could be sent as a prompt.
pub(super) fn has_model_picker(agent: &spaceport_client::protocol::ClientShellAgent) -> bool {
    agent.agent.as_deref() == Some("claude")
}

/// `/model` and Enter, which open Claude's full picker. The text goes after
/// an unsent prompt, if there is one. Alt+P keeps that prompt, but its picker
/// hides the effort control in a pane of fewer than about 40 rows.
fn model_picker_input() -> [spaceport_client::protocol::ClientPaneInputEvent; 2] {
    [
        spaceport_client::protocol::ClientPaneInputEvent::TextCommit("/model".into()),
        crate::menu::enter_key(),
    ]
}

fn glyph(path: &'static str, color: u32) -> Svg {
    svg()
        .path(path)
        .size(px(STATUS_GLYPH))
        .flex_none()
        .text_color(rgb(color))
}

fn version(theme: &crate::config::Theme) -> Stateful<Div> {
    div()
        .id("status-version")
        .debug_selector(|| "status-version".into())
        .role(Role::Label)
        .aria_value(fl!("status-bar-version", version = APP_VERSION))
        .flex_none()
        .whitespace_nowrap()
        .text_color(rgb(theme.muted))
        .child(APP_VERSION)
}

#[cfg(test)]
mod tests;
