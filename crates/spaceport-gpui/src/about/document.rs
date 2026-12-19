//! The 1.0 route's document: the stage, the transport that drives it,
//! the reading area the release facts live in, and the footer that closes it.
//!
//! The reading area is where every word of the box lives, and nothing may enter
//! it: no animated pixel and no options surface shares its box, which is why the
//! stage and the options are drawn above it rather than over it. It is set in
//! the window's own mono face on the panel's own surface, so the ground under the
//! words never comes from the scene.
//!
//! The stage is the one elastic piece. [`Room::stage`] makes it 16:9 of the
//! narrower of the panel's width and the height the document leaves it, so a
//! compact window shrinks the picture instead of pushing the document off the
//! panel, and the reading area keeps [`reading_room`] at any size.

use super::nfo::RowInk;
use crate::SpaceportWindow;
use crate::fonts::StyledFont;
use crate::i18n::fl;
use crate::sidebar::label_text;
use gpui::{prelude::*, *};

/// The stage's aspect: the Dev Kit's Vector surface is 800 × 450.
pub(super) const ASPECT: f32 = 16. / 9.;
/// The height the transport row keeps at the window's normal text size. The
/// reference starts every control from this, and a larger text size grows the
/// row rather than shrinking the type.
pub(super) const TRANSPORT: f32 = 34.;
/// The height the footer keeps: one line of the OK action's own size.
const FOOTER: f32 = 32.;
/// How many lines the standard English release sets at the panel's width, and
/// with them the room it keeps in the panel: its rows, the group rules between
/// its blocks and the little slack a longer translation spends before the
/// panel's own scroller carries the rest. Four of its rows wrap at 466 px — the
/// summary, the independence note, the modifications line and the notices
/// address — so this counts the whole document rather than a guess at it.
const READING_LINES: f32 = 21.;
/// The smallest stage the box draws: below this the picture has stopped being a
/// picture, so a window that short scrolls the panel instead.
const STAGE_MIN: f32 = 120.;
/// The gap between the stage and the transport under it.
const STAGE_GAP: f32 = 4.;
/// The share of the window's text size the reading area sets its rows at,
/// against the 12 px the window's chrome starts from. The reference asks for
/// near 13 px mono at the normal size; this reads a little under it, because at
/// 13 px four more rows of the standard English release wrap at the panel's
/// width and the stage loses a quarter of its height at 505 × 627 to make the
/// room back. A larger window text size still sets a larger document.
const READING_SHARE: f32 = 12.5 / 12.;
/// The bounds a huge or tiny window text size still sets the document in.
const READING_SIZE: std::ops::RangeInclusive<f32> = 11.0..=16.0;
/// The reading area's line height, in the band the reference sets: a release
/// file is read in blocks, so its rows sit closer than prose.
const READING_LEADING: f32 = 1.35;
/// The panel chrome's own margins, as `spaceport_menu::chrome` takes them: the
/// 32 px it keeps off the viewport's edge, the 6 px it pads each side, the 1 px
/// border, the 24 px gutters it sizes itself inside, and the 480 px cap the
/// About box's longest row asks for. The box measures itself against what is
/// left of the viewport once those are spent.
const PANEL_INSET: f32 = 32.;
const PANEL_PADDING: f32 = 12.;
const PANEL_BORDER: f32 = 2.;
const PANEL_GUTTER: f32 = 24.;
const PANEL_WIDTH: f32 = 480.;
/// The few pixels the document leaves under its footer: a panel whose content
/// is exactly its own maximum height rounds one way or the other, and the box
/// would be clipped by a pixel. The stage gives up these pixels first.
const HEADROOM: f32 = 6.;

/// The size the reading area's rows are set at, at a window text size of `text`.
pub(super) fn reading_size(text: f32) -> f32 {
    (text * READING_SHARE).clamp(*READING_SIZE.start(), *READING_SIZE.end())
}

/// The reading area's line height at a row size of `size`.
pub(super) fn reading_leading(size: f32) -> f32 {
    size * READING_LEADING
}

/// The room the reading area keeps: the lines the standard release sets at the
/// panel's width, which is what the stage is asked to leave it.
pub(super) fn reading_room(text: f32) -> f32 {
    READING_LINES * reading_leading(text)
}

/// The room the box has to lay itself out in: the panel's own content box, in
/// the logical pixels the stage and the document are measured in.
#[derive(Clone, Copy, Debug)]
pub(super) struct Room {
    /// The panel's content width.
    pub(super) width: f32,
    /// The panel's content height: what the viewport leaves the box.
    pub(super) height: f32,
}

impl Room {
    /// The room a viewport of `viewport` leaves the box.
    pub(super) fn of(viewport: Size<Pixels>) -> Self {
        let width = f32::from(viewport.width);
        let height = f32::from(viewport.height);
        Self {
            width: (width - PANEL_GUTTER).min(PANEL_WIDTH) - PANEL_PADDING - PANEL_BORDER,
            height: height - PANEL_INSET - PANEL_PADDING - PANEL_BORDER - HEADROOM,
        }
    }

    /// The stage's box: 16:9 of the narrower of the panel's width and the height
    /// the transport, the reading area and the footer leave. Expanded, the stage
    /// takes every pixel the document gave up.
    pub(super) fn stage(&self, expanded: bool, text: f32) -> Size<Pixels> {
        let reserved = if expanded {
            TRANSPORT + FOOTER
        } else {
            TRANSPORT + FOOTER + STAGE_GAP + reading_room(text)
        };
        let asked = (self.height - reserved).max(STAGE_MIN);
        let width = self.width.min(asked * ASPECT).max(0.);
        size(px(width), px(width / ASPECT))
    }
}

impl SpaceportWindow {
    /// The whole document: the stage, the transport that drives it, the reading
    /// area and the footer, in the order the reader reads them.
    pub(super) fn render_about_document(&self, room: Room, cx: &mut Context<Self>) -> Div {
        let text = reading_size(self.config.ui.size);
        let ink = RowInk::on_surface(&self.theme);
        let reading = (!self.about.expanded).then(|| self.render_about_reading(text, ink, cx));
        div()
            .debug_selector(|| "about".into())
            .flex()
            .flex_col()
            .items_center()
            .w_full()
            .text_font(&self.config.terminal)
            .text_size(px(text))
            .line_height(px(reading_leading(text)))
            .child(self.render_about_stage(&room, cx))
            .child(self.render_about_transport(room.width, text, cx))
            .child(
                div()
                    .flex_none()
                    .w_full()
                    .pt(px(STAGE_GAP))
                    .children(reading),
            )
            .child(self.render_about_footer(text, cx))
    }

    /// The release facts, in their own ground: every row the NFO has always
    /// said, one line a field, with no pixel and no control among them.
    ///
    /// The box keeps the room the standard release needs and scrolls a longer
    /// one — a translation that runs on, a worktree's two extra rows, a larger
    /// text size — rather than growing the document past the panel. Its scroll
    /// position lives in the session, so an expansion gives it back.
    pub(super) fn render_about_reading(
        &self,
        text: f32,
        ink: RowInk,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        div()
            .id("about-reading")
            .debug_selector(|| "about-reading".into())
            .flex()
            .flex_col()
            .items_start()
            .w_full()
            .flex_none()
            .max_h(px(reading_room(text)))
            .overflow_y_scroll()
            .track_scroll(&self.about.reading)
            .bg(rgb(self.theme.surface))
            .px(px(text * 0.4))
            .child(self.render_about_name())
            .child(self.render_about_fields(text, ink, true, cx))
            .children(self.render_about_build(ink))
            .child(self.render_about_sites(text))
            .child(self.render_about_fine_print(text, ink))
            .child(self.render_about_greets(text, ink))
    }

    /// The sign-off: the greeting an NFO file closes on, and the localized OK.
    /// A box whose music stopped by itself says so here, in the line the greeting
    /// would have taken: one line either way, so no row of the document moves and
    /// nothing waits to be dismissed.
    ///
    /// The greeting is the classic route's marquee message, said once and still:
    /// its own selector is what the review reads it by, beside the marquee band
    /// the overlay rides.
    pub(super) fn render_about_footer(&self, text: f32, cx: &mut Context<Self>) -> Div {
        let muted = rgb(RowInk::on_surface(&self.theme).muted);
        let said = match self.about.stopped {
            Some(stopped) => stopped.message(),
            None => fl!(
                "about-marquee",
                publisher = super::PUBLISHER,
                name = crate::constants::WINDOW_TITLE
            ),
        };
        div()
            .debug_selector(|| "about-footer".into())
            .flex()
            .flex_none()
            .items_center()
            .justify_between()
            .gap(px(text * 0.6))
            .w_full()
            .min_h(px(FOOTER))
            .pt(px(text * 0.4))
            .px(px(text * 0.4))
            .text_color(muted)
            .child(
                div()
                    .debug_selector(|| "about-greeting".into())
                    .flex_1()
                    .child(
                        div()
                            .when(self.about.stopped.is_some(), |word| {
                                word.debug_selector(|| "about-music-stopped".into())
                            })
                            .child(label_text(&said)),
                    ),
            )
            .child(div().flex_none().child(self.render_about_close(text, cx)))
    }
}
