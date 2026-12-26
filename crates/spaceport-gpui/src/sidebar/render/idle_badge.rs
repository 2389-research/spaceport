// ABOUTME: Measures and paints an idle age for the title line or a custom row.
// ABOUTME: Keeps the full spoken state available when the icon alone fits.

use crate::{
    config::FontConfig,
    direction::Logical,
    sidebar::{cell::RowContext, glyph_width, label_text, line_height, scaled},
};
use gpui::{prelude::*, *};
use spaceport_icons::Icons;
use spaceport_settings::AgentIdleIcon;
use unicode_width::UnicodeWidthStr;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::sidebar) enum Parts {
    Both,
    Duration,
    Icon,
}

/// Breakpoints are in usable pixels at the default 12pt sidebar size.
pub(in crate::sidebar) fn parts(room: f32, font: &FontConfig, icon: AgentIdleIcon) -> Parts {
    if icon == AgentIdleIcon::None {
        Parts::Duration
    } else if room >= scaled(font, 168.) {
        Parts::Both
    } else if room >= scaled(font, 136.) {
        Parts::Duration
    } else {
        Parts::Icon
    }
}

/// Reserve the badge before the layout budgets names and metadata. The row
/// speaks the full state once, even when only the icon fits on screen.
pub(super) fn badge(
    id: &str,
    age: &str,
    state: &str,
    icon: AgentIdleIcon,
    row: &RowContext<'_>,
    available: f32,
) -> (f32, Stateful<Div>) {
    let font = row.font;
    let gap = row.look.density.gap();
    let room = row.look.content_width(row.width) - row.nest - row.indicators.width(font) - gap;
    let parts = parts(room, font, icon);
    let size = scaled(font, 13.);
    let spacing = scaled(font, 4.);
    let duration = (age.width() as f32 * glyph_width(font)).ceil() + spacing;
    let width = match parts {
        Parts::Both => size + spacing + duration,
        Parts::Duration => duration,
        Parts::Icon => size,
    }
    .min((room - gap).min(available).max(0.));
    let color = row.theme.subtext();
    let (foreground, surface) = (row.theme.foreground, row.theme.active);
    let hint = SharedString::from(state);
    let badge = div()
        .id("idle-age")
        .debug_selector(|| format!("idle-age-{id}"))
        .w(px(width))
        .h(px(line_height(font)))
        .flex_none()
        .self_center()
        .row()
        .items_center()
        .justify_center()
        .gap(px(spacing))
        .overflow_hidden()
        .whitespace_nowrap()
        .text_color(rgb(color))
        .when(parts != Parts::Duration, |badge| {
            badge.when_some(Icons::idle_path(icon), |badge, path| {
                badge.child(
                    svg()
                        .path(path)
                        .size(px(size))
                        .flex_none()
                        .text_color(rgb(color))
                        .debug_selector(|| format!("idle-{}-{id}", icon.as_str())),
                )
            })
        })
        .when(parts != Parts::Icon, |badge| badge.child(label_text(age)))
        .tooltip(move |_, cx| {
            cx.new(|_| crate::hint::Hint {
                text: hint.clone(),
                foreground,
                surface,
            })
            .into()
        });
    (width, badge)
}
