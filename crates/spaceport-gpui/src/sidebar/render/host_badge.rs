// ABOUTME: Pins the host to the directory line of a built-in agent row.
// ABOUTME: Uses the configured host color or a stable tint derived from the label.
use crate::{
    direction::Logical,
    sidebar::{cell::RowContext, glyph_width, label_text, line_height, scaled},
};
use gpui::{prelude::*, *};
use spaceport_settings::{contrast, mix};
use std::borrow::Cow;
use unicode_segmentation::UnicodeSegmentation;
use unicode_width::UnicodeWidthStr;

#[cfg(test)]
mod tests;

fn tint(host: &str, configured: Option<u32>) -> u32 {
    configured.unwrap_or_else(|| {
        let hue = crate::identity::hash::owner_hash("sidebar-host", host) % 360;
        u32::from(hsla(hue as f32 / 360., 0.65, 0.76, 1.).to_rgb()) >> 8
    })
}

fn colors(base: u32, tint: u32, selected: bool) -> (u32, u32) {
    let background = mix(base, tint, if selected { 22 } else { 14 });
    (contrast::ink(tint, &[background], 4.5), background)
}

/// Machines often differ only by a numeric suffix. Keep it intact when space allows.
fn short_name(host: &str, columns: usize) -> Cow<'_, str> {
    if columns == 0 {
        return Cow::Borrowed("");
    }
    if host.width() <= columns {
        return Cow::Borrowed(host);
    }
    let mut suffix = "";
    let limit = (columns / 2).min(4);
    for (index, _) in host.grapheme_indices(true).rev() {
        if host[index..].width() > limit {
            break;
        }
        suffix = &host[index..];
    }
    let prefix = spaceport_truncate::cut_width(host, columns - suffix.width() - 1).unwrap_or(host);
    Cow::Owned(format!("{prefix}…{suffix}"))
}

pub(super) fn badge(
    id: &str,
    host: &str,
    configured: Option<u32>,
    selected: bool,
    row: &RowContext<'_>,
    available: f32,
) -> (f32, Stateful<Div>) {
    let font = row.font;
    let (ink, background) = colors(
        row.theme.sidebar_background(),
        tint(host, configured),
        selected,
    );
    let icon = scaled(font, 11.);
    let gap = scaled(font, 4.);
    let show_icon = available >= scaled(font, 180.);
    let padding = scaled(font, if show_icon { 5. } else { 3. });
    let chrome = 2. * padding + if show_icon { icon + gap } else { 0. };
    let glyph = glyph_width(font) * 11. / 12.;
    let room = (available * 0.55 - chrome).max(0.);
    let label = short_name(host, (room / glyph) as usize);
    let width = (chrome + (label.width() as f32 * glyph).ceil()).min(available.max(0.));
    let height = line_height(font);
    let hint = SharedString::from(host);
    let (foreground, surface) = (row.theme.foreground, row.theme.active);
    let badge = div()
        .id("agent-host")
        .debug_selector(|| format!("agent-host-{id}"))
        .row()
        .flex_none()
        .items_center()
        .justify_center()
        .w(px(width))
        .h(px(height))
        .gap(px(gap))
        .rounded(px(scaled(font, 4.)))
        .bg(rgb(background))
        .text_color(rgb(ink))
        .text_size(px(icon))
        .line_height(px(height))
        .whitespace_nowrap()
        .overflow_hidden()
        .when(show_icon, |badge| {
            badge.child(
                svg()
                    .path("icons/computer.svg")
                    .size(px(icon))
                    .flex_none()
                    .text_color(rgb(ink)),
            )
        })
        .child(label_text(&label))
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
