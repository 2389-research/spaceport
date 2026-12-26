// ABOUTME: Saves targeted native preferences through the managed-config lock.
// ABOUTME: Preserves unrelated settings and comments in personal overrides.
//! Targeted native preference edits, serialized by the managed-config lock.
use crate::{
    AgentEntry, AgentsPlacement, AppIcon, Axis, ChatLauncher, ChatLayoutMode,
    ClipboardToastPosition, ClosePrompt, Config, Error, Feature, LOCAL_CONFIG, NotificationConfig,
    Result, SelectMode, SidebarOverrides, Sides, SoundConfig, StatusIcons, TabLayoutMode, chat,
    edit::{NewTable, set, table_at},
    sidebar_style::{Ambient, AmbientColours, AmbientOrnaments, DeviceFooter},
    status_bar,
    toml_value::spelled,
};
use spaceport_client::protocol::ToastHerdrPosition;
use std::{fs, io::ErrorKind, path::Path};

#[derive(Clone, Debug, PartialEq)]
pub enum Preference {
    /// `agent_entry`: which way the next agent selection visits it.
    AgentEntry(AgentEntry),
    AgentIdleIcon(crate::AgentIdleIcon),
    AgentsPlacement(AgentsPlacement),
    /// `app_icon`: the artwork the Dock and the About box show.
    AppIcon(AppIcon),
    QuietAfter(crate::QuietAfter),
    /// `[chat] glide`: whether chats scroll smoothly to new output.
    ChatGlide(bool),
    /// `[chat] launcher`: where tab strips offer one-click chats.
    ChatLauncher(ChatLauncher),
    /// `[chat] layout`: how chat views draw.
    ChatLayout(ChatLayoutMode),
    /// `[chat] max_width`: the reading column, or zero for full width.
    ChatMaxWidth(u16),
    ConfirmCloseTab(ClosePrompt),
    /// `language`: `system` or the BCP 47 tag the windows show.
    Language(spaceport_i18n::Language),
    ConfirmClosePane(ClosePrompt),
    ShowNetworkQuality(bool),
    ShowHostLoad(bool),
    ShowListeningPorts(bool),
    ShowAgentIdleAge(bool),
    ShowAgentsHeader(bool),
    /// `show_core_groups`: the sidebar's Core groups section.
    ShowCoreGroups(bool),
    /// `herdr_2_terminals`: new tabs on this computer run in herdr-core.
    Herdr2Terminals(bool),
    /// `herdr_core_enabled`: whether the next app session runs Core.
    HerdrCoreEnabled(bool),
    /// `rex_enabled`: whether the next app session can use Rex on macOS or Linux.
    RexEnabled(bool),
    /// `share_enabled`: whether this instance leaves a presence record for
    /// peers, and lists the ones they leave beside it.
    ShareEnabled(bool),
    ShowSidebarSearch(bool),
    ShowRepositoryIcons(bool),
    ShowWindowControls(bool),
    /// `status_icons`: the set agent status is drawn with.
    StatusIcons(StatusIcons),
    /// `[tab_labels] agent_title`: unnamed tabs show their agent's title.
    TabAgentTitle(bool),
    /// `tab_layout`: how tab strips draw their tabs.
    TabLayout(TabLayoutMode),
    /// `edge_rail`: the bar on busy and finished rows.
    EdgeRail(bool),
    ShowDeviceIcons(bool),
    SmoothScroll(bool),
    FocusFollowsMouse(bool),
    NotificationEnabled(Option<bool>),
    NotificationDelay(Option<u64>),
    NotificationPosition(Option<ToastHerdrPosition>),
    /// `[notifications] finished`: GUI-only, so there is no shared value to follow.
    NotificationFinished(bool),
    ClipboardEnabled(Option<bool>),
    ClipboardPosition(Option<ClipboardToastPosition>),
    /// `[terminal] padding_x` or `padding_y`: both sides of one axis.
    TerminalPadding(Axis, Sides),
    /// `[sound] volume`, in percent.
    SoundVolume(u8),
    StatusBar(status_bar::Edit),
    /// One `[features]` flag.
    Feature(Feature, bool),
    /// `None` removes the override so the layout preset's value applies.
    SidebarIndent(Option<f32>),
    SidebarRowPadding(Option<f32>),
    SidebarRowGap(Option<f32>),
    SidebarHostGap(Option<f32>),
    SidebarSelect(SelectMode),
    /// `[sidebar] activity_bar`: whether the icon column leads the window.
    SidebarActivityBar(bool),
    /// `[sidebar] ambient`: the ambient animation behind the sidebar rows.
    SidebarAmbient(Ambient),
    /// `[sidebar] ambient_colours`: whose colours the ambient scene draws in.
    SidebarAmbientColours(AmbientColours),
    /// `[sidebar] ambient_colour_studies`: the studies that always draw their
    /// own pair, whatever `ambient_colours` says for the rest. An empty list
    /// removes the key.
    SidebarAmbientColourStudies(Vec<Ambient>),
    /// `[sidebar] ambient_ornaments`: whether the ambient scene draws the
    /// ornamentals its instrument adds around the figure.
    SidebarAmbientOrnaments(AmbientOrnaments),
    /// `[sidebar] device_footer`: when the sidebar draws its device footer.
    SidebarDeviceFooter(DeviceFooter),
    /// `None` removes the host's colour.
    HostColor {
        host: String,
        color: Option<u32>,
    },
}

/// A `[sidebar]` metric key, checked against the parser's band table.
fn sidebar_metric(
    key: &'static str,
    value: Option<f32>,
) -> Result<(Option<&'static str>, &'static str, Option<toml_edit::Value>)> {
    if let Some(value) = value {
        SidebarOverrides::check(key, value)?;
    }
    Ok((
        Some("sidebar"),
        key,
        value.map(|value| toml_edit::Value::from(f64::from(value))),
    ))
}

impl Config {
    pub fn save_preference(edit: Preference) -> Result<()> {
        let (_lock, local) = Self::prepare_files(&Self::path()?)?;
        Self::save_preference_path(edit, &local)
    }

    #[allow(clippy::too_many_lines, reason = "2026-11-27 baseline: 189 lines")]
    pub fn save_preference_path(edit: Preference, path: &Path) -> Result<()> {
        let result = (|| -> Result<()> {
            let text = match fs::read_to_string(path) {
                Ok(text) => text,
                Err(error) if error.kind() == ErrorKind::NotFound => LOCAL_CONFIG.into(),
                Err(error) => return Err(error.into()),
            };
            let mut document = text.parse::<toml_edit::DocumentMut>()?;
            // Outlives the match so a host's name can be the key it yields.
            let host_name;
            // The table, by its dotted name, then the key, which is never
            // split: a host's name may hold a dot of its own.
            let (table, key, value): (Option<&'static str>, &str, _) = match edit {
                Preference::QuietAfter(after) => (None, "quiet_after", Some(spelled(after)?)),
                Preference::AgentEntry(entry) => (None, "agent_entry", Some(entry.name().into())),
                Preference::AgentIdleIcon(icon) => {
                    (None, "agent_idle_icon", Some(icon.as_str().into()))
                }
                Preference::AgentsPlacement(placement) => {
                    (None, "agents_placement", Some(spelled(placement)?))
                }
                Preference::AppIcon(icon) => (None, "app_icon", Some(icon.name().into())),
                Preference::ChatGlide(value) => (Some("chat"), "glide", Some(value.into())),
                Preference::ChatLauncher(launcher) => {
                    (Some("chat"), "launcher", Some(launcher.name().into()))
                }
                Preference::ChatLayout(mode) => (Some("chat"), "layout", Some(mode.name().into())),
                Preference::ChatMaxWidth(width) => {
                    chat::check_max_width(width)?;
                    (Some("chat"), "max_width", Some(i64::from(width).into()))
                }
                Preference::ConfirmCloseTab(prompt) => {
                    (None, "confirm_close_tab", Some(spelled(prompt)?))
                }
                Preference::Language(language) => {
                    (None, "language", Some(language.to_string().into()))
                }
                Preference::ConfirmClosePane(prompt) => {
                    (None, "confirm_close_pane", Some(spelled(prompt)?))
                }
                Preference::ShowNetworkQuality(value) => {
                    (None, "show_network_quality", Some(value.into()))
                }
                Preference::ShowHostLoad(value) => (None, "show_host_load", Some(value.into())),
                Preference::ShowListeningPorts(value) => {
                    (None, "show_listening_ports", Some(value.into()))
                }
                Preference::ShowAgentIdleAge(value) => {
                    (None, "show_agent_idle_age", Some(value.into()))
                }
                Preference::ShowAgentsHeader(value) => {
                    (None, "show_agents_header", Some(value.into()))
                }
                Preference::ShowCoreGroups(value) => (None, "show_core_groups", Some(value.into())),
                Preference::Herdr2Terminals(value) => {
                    (None, "herdr_2_terminals", Some(value.into()))
                }
                Preference::HerdrCoreEnabled(value) => {
                    (None, "herdr_core_enabled", Some(value.into()))
                }
                Preference::RexEnabled(value) => (None, "rex_enabled", Some(value.into())),
                Preference::ShareEnabled(value) => (None, "share_enabled", Some(value.into())),
                Preference::ShowSidebarSearch(value) => {
                    (None, "show_sidebar_search", Some(value.into()))
                }
                Preference::ShowRepositoryIcons(value) => {
                    (None, "show_repository_icons", Some(value.into()))
                }
                Preference::ShowDeviceIcons(value) => {
                    (None, "show_device_icons", Some(value.into()))
                }
                Preference::ShowWindowControls(value) => {
                    (None, "show_window_controls", Some(value.into()))
                }
                Preference::SmoothScroll(value) => (None, "smooth_scroll", Some(value.into())),
                Preference::StatusIcons(value) => {
                    (None, "status_icons", Some(value.as_str().into()))
                }
                Preference::EdgeRail(value) => (None, "edge_rail", Some(value.into())),
                Preference::TabAgentTitle(value) => {
                    (Some("tab_labels"), "agent_title", Some(value.into()))
                }
                Preference::TabLayout(mode) => (None, "tab_layout", Some(mode.name().into())),
                Preference::FocusFollowsMouse(value) => {
                    (None, "focus_follows_mouse", Some(value.into()))
                }
                Preference::NotificationEnabled(value) => {
                    (Some("notifications"), "enabled", value.map(Into::into))
                }
                Preference::NotificationDelay(value) => {
                    if value.is_some_and(|value| value > NotificationConfig::MAX_DELAY_SECONDS) {
                        return Err(crate::herdr_settings::Error::ToastDelay.into());
                    }
                    (
                        Some("notifications"),
                        "delay_seconds",
                        value.map(|value| toml_edit::Value::from(value as i64)),
                    )
                }
                Preference::NotificationPosition(value) => (
                    Some("notifications"),
                    "position",
                    value.map(spelled).transpose()?,
                ),
                Preference::NotificationFinished(value) => {
                    (Some("notifications"), "finished", Some(value.into()))
                }
                Preference::ClipboardEnabled(value) => {
                    (Some("clipboard_toast"), "enabled", value.map(Into::into))
                }
                Preference::ClipboardPosition(value) => (
                    Some("clipboard_toast"),
                    "position",
                    value.map(spelled).transpose()?,
                ),
                Preference::SidebarIndent(value) => sidebar_metric("indent", value)?,
                Preference::SidebarRowPadding(value) => sidebar_metric("row_padding", value)?,
                Preference::SidebarRowGap(value) => sidebar_metric("gap", value)?,
                Preference::SidebarHostGap(value) => sidebar_metric("host_gap", value)?,
                Preference::SidebarSelect(mode) => {
                    (Some("sidebar"), "select", Some(spelled(mode)?))
                }
                Preference::SidebarActivityBar(value) => {
                    (Some("sidebar"), "activity_bar", Some(value.into()))
                }
                Preference::SidebarAmbient(ambient) => {
                    (Some("sidebar"), "ambient", Some(spelled(ambient)?))
                }
                Preference::SidebarAmbientColours(colours) => {
                    (Some("sidebar"), "ambient_colours", Some(spelled(colours)?))
                }
                Preference::SidebarAmbientColourStudies(studies) => (
                    Some("sidebar"),
                    "ambient_colour_studies",
                    (!studies.is_empty()).then(|| {
                        toml_edit::Value::Array(
                            studies.iter().map(|style| style.as_str()).collect(),
                        )
                    }),
                ),
                Preference::SidebarAmbientOrnaments(ornaments) => (
                    Some("sidebar"),
                    "ambient_ornaments",
                    Some(spelled(ornaments)?),
                ),
                Preference::SidebarDeviceFooter(footer) => {
                    (Some("sidebar"), "device_footer", Some(spelled(footer)?))
                }
                Preference::HostColor { host, color } => {
                    if let Some(color) = color.filter(|color| *color > 0xFF_FFFF) {
                        return Err(Error::InvalidHostColor {
                            host,
                            value: format!("#{color:x}"),
                        });
                    }
                    host_name = host;
                    (
                        Some("sidebar.hosts"),
                        host_name.as_str(),
                        color.map(|color| toml_edit::Value::from(format!("#{color:06x}"))),
                    )
                }
                Preference::StatusBar(edit) => {
                    let (key, value) = edit.entry()?;
                    (Some("status_bar"), key, Some(value))
                }
                Preference::SoundVolume(value) => {
                    if value > SoundConfig::MAX_VOLUME {
                        return Err(Error::InvalidSoundVolume);
                    }
                    (Some("sound"), "volume", Some(i64::from(value).into()))
                }
                Preference::Feature(feature, value) => {
                    (Some("features"), feature.key(), Some(value.into()))
                }
                Preference::TerminalPadding(axis, sides) => {
                    // A file written before `[terminal] padding_x` may still
                    // set the `[layout] sidebar_gap` that key replaced. This
                    // build reads none of it, so saving the horizontal side
                    // drops the stale key instead of leaving it behind.
                    if axis == Axis::X
                        && let Some(layout) = document
                            .get_mut("layout")
                            .and_then(toml_edit::Item::as_table_like_mut)
                    {
                        layout.remove("sidebar_gap");
                    }
                    // Whole pixels stay integers, as a person would write them.
                    let pixels = |side: f32| {
                        if side.fract() == 0. {
                            toml_edit::Value::from(side as i64)
                        } else {
                            toml_edit::Value::from(f64::from(side))
                        }
                    };
                    // Sides that agree are one number; a pair names each.
                    let value = if sides.start() == sides.end() {
                        pixels(sides.start())
                    } else {
                        toml_edit::Value::Array(
                            [sides.start(), sides.end()]
                                .map(pixels)
                                .into_iter()
                                .collect(),
                        )
                    };
                    (Some("terminal"), axis.key(), Some(value))
                }
            };
            let name = table.unwrap_or_default();
            let tables: Vec<&str> = name.split('.').filter(|part| !part.is_empty()).collect();
            // An emptied table stays, and an unset key's table is created, as
            // this writer always has: the file's text is a contract.
            let created = NewTable::Headed;
            let target = table_at(document.as_table_mut(), &tables, created).map_err(|depth| {
                // The part of the name that leads to the value in the way.
                let end = name
                    .match_indices('.')
                    .nth(depth)
                    .map_or(name.len(), |at| at.0);
                crate::herdr_settings::Error::Table(&name[..end])
            })?;
            match value {
                Some(value) => set(target, key, value),
                None => {
                    target.remove(key);
                }
            }
            Self::write_unless_broken(path, &text, &document.to_string())
        })();
        result.map_err(|error| error.at_path(path))
    }
}

#[cfg(test)]
mod tests;
