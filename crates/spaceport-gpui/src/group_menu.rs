//! The menu behind a group's "…" button: tabs other than a terminal to open
//! in the group (chat and listening ports),
//! a new chat through `herdr-acp`, closing tabs or the group, and splitting it.
//! A terminal tab comes from the group's "+". Closing a group closes no tab:
//! its tabs go to the group that takes its room.
// i18n: migrated
use crate::i18n::fl;
use crate::{
    SpaceportWindow,
    browser::{GroupId, Pick},
    listening_ports::Link,
    menu::Page,
    window::Flash,
};
use gpui::{prelude::*, *};
use spaceport_chat_protocol::Agent;
use spaceport_menu::group::render::{self, Entry};
use spaceport_menu::rows::{Detail, Mark, Row};

/// The most a port's process name takes in its row. Names run to 32
/// characters, and the address beside it is what tells ports apart.
const PROCESS_WIDTH: f32 = 64.;

/// How large a row's icon draws, and the room a row without one keeps so
/// labels line up.
const ICON_SIZE: f32 = 14.;

/// How many Core machines the menu lists, in Core's own order, so a catalog
/// that grows cannot push the rest of the menu off the page. Devices lists
/// them all.
const MAX_MACHINE_ROWS: usize = 50;

/// The most characters a machine's name keeps in its row, and in the selector
/// its tests read.
const MAX_MACHINE_CHARS: usize = 128;

#[derive(Clone, Debug, PartialEq, Eq)]
enum Action {
    /// Where a new Core terminal starts: this computer, or a machine Core
    /// added.
    NewTerminal {
        /// Core's saved machine name, which the spawn sends as `on`; `None`
        /// starts the terminal on this computer.
        machine: Option<String>,
        /// Core's word for the machine's connection while it cannot take a
        /// terminal, and `None` while it can.
        unavailable: Option<String>,
    },
    /// A new tab running a `herdr-acp` chat with the agent, and where it
    /// will run.
    Chat {
        agent: Agent,
        detail: String,
    },
    /// No new chat can start from this group, and why.
    ChatUnavailable(String),
    /// One of the focused workspace's listening ports and where it opens.
    Port {
        number: u16,
        process: String,
        link: Link,
    },
    /// Closes the tab the group shows, as the tab's own close button does.
    Close,
    /// Closes every tab of the group but the one it shows, one after
    /// another, each as its own close button does.
    CloseOthers,
    /// Closes the group; its tabs go to the group that takes its room.
    CloseGroup,
    Split,
}

impl Action {
    /// The row's text, which for a port is where its page opens.
    fn label(&self) -> SharedString {
        match self {
            Self::NewTerminal { machine: None, .. } => fl!("group-menu-this-computer").into(),
            Self::NewTerminal {
                machine: Some(name),
                ..
            } => spaceport_client::text::safe_text(name, MAX_MACHINE_CHARS).into(),
            Self::Chat { agent, .. } => agent.display_name().into(),
            Self::ChatUnavailable(_) => fl!("group-menu-new-chat").into(),
            Self::Port { link, .. } => link.label().into(),
            Self::Close => fl!("group-menu-close-tab").into(),
            Self::CloseOthers => fl!("group-menu-close-others").into(),
            Self::CloseGroup => fl!("group-menu-close-group").into(),
            Self::Split => fl!("group-menu-split-right").into(),
        }
    }

    /// The dimmed text after the label, which for a port is its process.
    fn detail(&self) -> Option<String> {
        match self {
            Self::NewTerminal { unavailable, .. } => unavailable.clone(),
            Self::Chat { detail, .. } => Some(detail.clone()).filter(|it| !it.is_empty()),
            Self::ChatUnavailable(reason) => Some(reason.clone()).filter(|it| !it.is_empty()),
            Self::Port { process, .. } => Some(process.clone()).filter(|it| !it.is_empty()),
            _ => None,
        }
    }

    fn icon(&self) -> Option<&'static str> {
        match self {
            // A terminal's own row carries no mark: what tells the machines
            // apart is their names.
            Self::NewTerminal { .. } => None,
            Self::Chat { agent, .. } => {
                Some(crate::icons::AgentIcon::from_identity(Some(agent.name())).path())
            }
            Self::ChatUnavailable(_) => Some("icons/error.svg"),
            Self::Port { .. } => Some("icons/arrow-right.svg"),
            Self::Split => Some("icons/split.svg"),
            Self::Close | Self::CloseOthers | Self::CloseGroup => None,
        }
    }

    /// Stable for tests: `Port5173` rather than the port's whole value.
    fn selector(&self) -> String {
        match self {
            Self::NewTerminal {
                machine: Some(name),
                ..
            } => {
                let name = spaceport_client::text::safe_text(name, MAX_MACHINE_CHARS);
                format!("group-menu-NewTerminal-{name}") // i18n: data
            }
            Self::NewTerminal { machine: None, .. } => "group-menu-NewTerminal-here".to_owned(), // i18n: data
            Self::Port { number, .. } => format!("group-menu-Port{number}"), // i18n: data
            Self::Chat { agent, .. } => format!("group-menu-Chat-{agent}"),  // i18n: data
            Self::ChatUnavailable(_) => "group-menu-ChatUnavailable".to_owned(), // i18n: data
            action => format!("group-menu-{action:?}"),
        }
    }

    /// Which run of rows this one belongs to; a rule separates runs.
    fn section(&self) -> u8 {
        match self {
            Self::NewTerminal { .. } => 0,
            Self::Chat { .. } | Self::ChatUnavailable(_) => 1,
            Self::Port { .. } => 2,
            Self::Close | Self::CloseOthers | Self::CloseGroup => 3,
            Self::Split => 4,
        }
    }

    /// The heading over the rows of this one's section, if it has one.
    fn heading(&self) -> Option<String> {
        match self {
            Self::NewTerminal { .. } => Some(fl!("group-menu-new-terminal")),
            Self::Chat { .. } | Self::ChatUnavailable(_) => Some(fl!("group-menu-new-chat")),
            Self::Port { .. } => Some(fl!("group-menu-listening")),
            _ => None,
        }
    }
}

pub(crate) struct GroupMenu {
    group: GroupId,
    selected: Option<usize>,
    /// The panel's own scroll, so a row the keyboard selects past a long
    /// list of ports scrolls into view.
    scroll: ScrollHandle,
}

/// The group menu's rows, as the crate paints them: what each shows, the run
/// of rows it belongs to, and the heading over that run.
fn entries(actions: &[Action]) -> Vec<Entry> {
    actions
        .iter()
        .map(|action| Entry {
            row: Row {
                label: action.label().to_string(),
                selector: action.selector(),
                label_selector: Some(format!("{}-label", action.selector())),
                detail: action.detail().map(|text| Detail {
                    selector: format!("{}-detail", action.selector()),
                    text,
                    max_width: matches!(action, Action::Port { .. }).then_some(PROCESS_WIDTH),
                }),
                mark: Some(match action.icon() {
                    Some(icon) => Mark::Icon(icon),
                    None => Mark::Room,
                }),
                ..Row::default()
            },
            section: action.section(),
            heading: action.heading(),
        })
        .collect()
}

/// The panel child that draws `actions[index]`: the heading before the
/// first row of a headed section, such as "Listening", is a child of its own.
fn child_index(actions: &[Action], index: usize) -> usize {
    render::child_index(&entries(actions), index)
}

impl SpaceportWindow {
    /// The rows worth offering for `group`. Ports come from the last scan,
    /// so they follow the status bar's. Closing
    /// belongs to a split: a lone group has nowhere else to keep its tabs.
    fn group_actions(&self, group: GroupId, cx: &App) -> Vec<Action> {
        let mut actions = self.new_terminal_actions(group, cx);
        match self.chat_entry(Some(group), cx) {
            Ok(entry) => {
                let detail = entry.detail();
                let agents = self.chat_agents();
                if agents.is_empty() {
                    // A host that answered with no agent, unlike one not
                    // asked yet, is a reason the user cannot fix here.
                    if self.chat_agents_known() {
                        actions.push(Action::ChatUnavailable(fl!(
                            "chat-entry-no-agents",
                            host = crate::chat::host_label(&entry.host)
                        )));
                    }
                } else {
                    actions.extend(agents.into_iter().map(|agent| Action::Chat {
                        agent,
                        detail: detail.clone(),
                    }));
                }
            }
            // ACP chats turned off in Settings are a choice, not an
            // unsupported capability: the menu stays quiet.
            Err(crate::chat::StartError::Disabled) => {}
            Err(error) => actions.push(Action::ChatUnavailable(error.to_string())),
        }
        if let Some((_, _, listed)) = self
            .selected_core_group()
            .is_none()
            .then(|| self.focused_listening_ports())
            .flatten()
        {
            actions.extend(listed.ports.iter().filter_map(|port| {
                Some(Action::Port {
                    number: port.number,
                    process: port.process.clone(),
                    link: port.link(listed.origin)?,
                })
            }));
        }
        if self.is_split() {
            let pick = self.group_pick(group);
            if pick.is_some() {
                actions.push(Action::Close);
            }
            if self
                .group_tabs(group, cx)
                .iter()
                .any(|tab| Some(tab) != pick.as_ref())
            {
                actions.push(Action::CloseOthers);
            }
            actions.push(Action::CloseGroup);
        }
        actions.push(Action::Split);
        actions
    }

    /// Where a new Core terminal can start in `group`: this computer first,
    /// then each machine Core lists, so the choice sits where the group's
    /// other new-tab rows do. Only the group in use can be a Core group, so a
    /// menu on another group of a split offers no such rows: a terminal there
    /// would start in the group in use, and the group in use has its own rows.
    fn new_terminal_actions(&self, group: GroupId, cx: &App) -> Vec<Action> {
        if self.active_group() != Some(group) || !self.new_tabs_use_core() {
            return Vec::new();
        }
        let mut actions = vec![Action::NewTerminal {
            machine: None,
            unavailable: None,
        }];
        actions.extend(
            crate::core_terminals::machine_targets(cx)
                .into_iter()
                .take(MAX_MACHINE_ROWS)
                .map(|target| Action::NewTerminal {
                    machine: Some(target.name),
                    unavailable: (!target.connected).then_some(target.state),
                }),
        );
        actions
    }

    pub(crate) fn open_group_menu(
        &mut self,
        group: GroupId,
        anchor: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.open_menu(window, cx) {
            return;
        }
        self.menu.anchor = anchor;
        self.menu.page = Some(Page::Group);
        self.menu.group = Some(GroupMenu {
            group,
            selected: None,
            scroll: ScrollHandle::new(),
        });
    }

    fn activate_group_menu(&mut self, action: Action, window: &mut Window, cx: &mut Context<Self>) {
        let Some(group) = self.menu.group.as_ref().map(|menu| menu.group) else {
            return;
        };
        self.dismiss_menu(window, cx);
        self.activate_group(group, window, cx);
        match action {
            Action::NewTerminal { machine, .. } => {
                self.new_core_terminal_on(machine.as_deref(), window, cx)
            }
            Action::Chat { agent, .. } => self.start_chat_or_flash(agent, cx),
            Action::ChatUnavailable(reason) => {
                self.show_flash(Flash::warning(fl!("chat-start-failed", error = reason)), cx);
            }
            Action::Port { link, .. } => {
                let Some((endpoint, workspace)) = self
                    .focused_listening_ports()
                    .map(|(endpoint, workspace, _)| (endpoint.to_owned(), workspace.to_owned()))
                else {
                    return;
                };
                self.open_port_link(&endpoint, &workspace, &link, window, cx);
            }
            Action::Close => self.close_group_tab(group, window, cx),
            Action::CloseOthers => {
                let keep = self.group_pick(group);
                let others: Vec<Pick> = self
                    .group_tabs(group, cx)
                    .into_iter()
                    .filter(|tab| Some(tab) != keep.as_ref())
                    .collect();
                self.close_tabs(others, window, cx);
            }
            Action::CloseGroup => self.close_group(group, window, cx),
            Action::Split => self.split_group(group, window, cx),
        }
    }

    /// Closes the tab `group` shows, for Close Tab: a Herdr tab and a
    /// herdr-core tab that drives its panes through its confirmation, and a
    /// page at once.
    pub(crate) fn close_group_tab(
        &mut self,
        group: GroupId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match self.group_pick(group) {
            Some(Pick::Herdr(tab)) => self.open_tab_close(&tab, window, cx),
            Some(Pick::Page(id)) => self.close_tab(id, window, cx),
            None => {}
        }
    }

    pub(crate) fn group_menu_key(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(group) = self.menu.group.as_ref().map(|menu| menu.group) else {
            return;
        };
        let actions = self.group_actions(group, cx);
        let Some(menu) = &mut self.menu.group else {
            return;
        };
        let key = event.keystroke.key.as_str();
        cx.stop_propagation();
        window.prevent_default();
        let count = actions.len();
        match key {
            "escape" => self.dismiss_menu(window, cx),
            "up" | "down" => {
                let selected = match (menu.selected, key) {
                    (None, "up") => count - 1,
                    (None, _) => 0,
                    (Some(i), "up") => (i + count - 1) % count,
                    (Some(i), _) => (i + 1) % count,
                };
                menu.selected = Some(selected);
                menu.scroll.scroll_to_item(child_index(&actions, selected));
                cx.notify();
            }
            "enter" => {
                if let Some(action) = menu.selected.and_then(|index| actions.get(index)).cloned() {
                    self.activate_group_menu(action, window, cx);
                }
            }
            _ => {}
        }
    }

    /// Fills the menu's `panel` with its rows. They are the panel's own
    /// children, which the panel's scroll handle addresses by index.
    pub(crate) fn render_group_menu(
        &self,
        panel: Stateful<Div>,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let Some(menu) = &self.menu.group else {
            return panel;
        };
        let theme = &self.theme;
        let actions = self.group_actions(menu.group, cx);
        // An open tunnel can be closed from its row, as from its chip. They
        // are laid before the rows so the painter's two handlers never hold
        // the window's context at once.
        let mut closing: Vec<Option<AnyElement>> = actions
            .iter()
            .map(|action| match action {
                Action::Port {
                    number,
                    link: Link::Tunnel(key),
                    ..
                } if self.port_forwards.is_open_listed(key) => Some(
                    crate::listening_ports::close_button(
                        format!("group-menu-close-Port{number}").into(), // i18n: data
                        key,
                        ICON_SIZE,
                        theme,
                        cx,
                    )
                    .into_any_element(),
                ),
                _ => None,
            })
            .collect();
        render::render_actions(
            panel.track_scroll(&menu.scroll).flex().flex_col(),
            &crate::menu::chrome::text(&self.config.ui),
            theme,
            &entries(&actions),
            menu.selected,
            |index| closing[index].take(),
            |index, row| {
                let action = actions[index].clone();
                row.on_hover(cx.listener(move |this, hovered, _, cx| {
                    if *hovered && let Some(menu) = &mut this.menu.group {
                        menu.selected = Some(index);
                        cx.notify();
                    }
                }))
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.activate_group_menu(action.clone(), window, cx)
                }))
            },
        )
    }
}

#[cfg(test)]
mod tests;
