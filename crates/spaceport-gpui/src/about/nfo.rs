//! The About box's credits, worded as a demoscene NFO file: the block-letter
//! mark, then one aligned row a field — the group, the version, the code
//! address, the greeting — in the terminal's own mono face.
//!
//! Every row is one message, so a translator words the whole line and the
//! stops that pad a field name stay put. Addresses are placeables, which
//! Fluent isolates, so a row reads right in either direction.
//!
//! The rows keep the debug selectors they have always had: they are what the
//! layout tests, QA and screen readers key on.

use super::demos::{Demo, Ink};
use super::mark;
use super::scene;
use super::session::{Copy, Field, Route};
use super::{
    ALACRITTY_NAME, AUTHOR, COPYRIGHT_YEAR, GPUI_NAME, LICENSE, LICENSE_URL, NOTICE, PUBLISHER,
    REPOSITORY, RUST_NAME, SHEPRD_NAME, UPSTREAM_REPOSITORY, WEBSITE,
};
use crate::SpaceportWindow;
use crate::config::Theme;
use crate::constants::HERDR_NAME;
use crate::contrast::ink;
use crate::fonts::StyledFont;
use crate::i18n::fl;
use crate::sidebar::label_text;
use gpui::{prelude::*, *};

/// The share of the window's text size the wordmark's cells are drawn at.
const MARK_SHARE: f32 = 0.72;
/// The share of the window's text size the rows are set at: small enough
/// that an address fits the panel, large enough to read.
const ROW_SHARE: f32 = 0.85;
/// The row size's own bounds, so a huge or tiny window text size still sets
/// the document as a document.
const ROW_SIZE: std::ops::RangeInclusive<f32> = 9.0..=13.0;

/// The two inks the document's rows draw in: the one a field name is muted
/// into, and the one the facts themselves are set in.
///
/// The legacy route measures both against the scene painted under them —
/// [`Ink`]'s own recipe — because a row over a moving field has to clear the
/// worst cell of it. The 1.0 route reads them against the panel's own surface
/// and nothing else, so a scene can never tint release text.
#[derive(Clone, Copy)]
pub(super) struct RowInk {
    pub(super) body: u32,
    pub(super) muted: u32,
}

impl RowInk {
    /// The rows' ink against the solid the panel paints behind them.
    pub(super) fn on_surface(theme: &Theme) -> Self {
        let asked = theme.contrast.mark_ratio();
        Self {
            body: ink(theme.foreground, &[theme.surface], asked),
            muted: ink(theme.muted, &[theme.surface], asked),
        }
    }
}

impl From<&Ink> for RowInk {
    fn from(ink: &Ink) -> Self {
        Self {
            body: ink.body,
            muted: ink.credits,
        }
    }
}

/// The size one cell of the wordmark is drawn at, at a window text size of
/// `text`: whole pixels, so the rows it stacks to land on the pixel grid and a
/// test can name the art's own height exactly.
pub(super) fn mark_size(text: f32) -> f32 {
    (text * MARK_SHARE).round().max(7.)
}

/// The size the document's rows are set at, at a window text size of `text`.
pub(super) fn row_size(text: f32) -> f32 {
    (text * ROW_SHARE).clamp(*ROW_SIZE.start(), *ROW_SIZE.end())
}

impl SpaceportWindow {
    /// The document the box says, over the stage `demo` paints in `ink`.
    pub(super) fn render_about_nfo(&self, demo: Demo, ink: &Ink, cx: &mut Context<Self>) -> Div {
        let text = row_size(self.config.ui.size);
        let rows = RowInk::from(ink);
        div()
            .debug_selector(|| "about".into())
            .flex()
            .flex_col()
            .items_center()
            .gap(px(text * 0.3))
            .px(px(10.))
            .pt(px(scene::margin(demo, self.config.ui.size)))
            .pb(px(scene::ROOM_BOTTOM))
            .text_font(&self.config.terminal)
            .text_size(px(text))
            .line_height(px(text * 1.2))
            .child(self.render_about_mark(ink))
            .child(self.render_about_name())
            .child(self.render_about_fields(text, rows, false, cx))
            .children(self.render_about_build(rows))
            .child(self.render_about_sites(text))
            .child(self.render_about_fine_print(text, rows))
            .child(self.render_about_greets(text, rows))
            .child(self.render_about_close(text, cx))
    }

    /// The name, set once in the document: a title above the fields on the 1.0
    /// route, and the line under the mark on the legacy one. It is the window's
    /// own title, kept verbatim in every language.
    pub(super) fn render_about_name(&self) -> Div {
        div()
            .debug_selector(|| "about-name".into())
            .child(crate::constants::WINDOW_TITLE) // i18n: data
    }

    /// The mark: the wordmark in block letters, each cell bevelled as the art
    /// records it, so the box opens on real ANSI art rather than a picture.
    fn render_about_mark(&self, ink: &Ink) -> Div {
        let palette = mark::Palette::of(&self.theme, &ink.stage);
        let size = mark_size(self.config.ui.size);
        div()
            .debug_selector(|| "about-icon".into())
            .flex()
            .flex_col()
            .items_start()
            .text_size(px(size))
            .line_height(px(size))
            .children(
                mark::MARK
                    .into_iter()
                    .zip(mark::MARK_SHADE)
                    .map(|(row, shade)| mark_row(row, shade, palette)),
            )
    }

    /// The fields: which version this is, who made it, where the code lives,
    /// and what it is.
    pub(super) fn render_about_fields(
        &self,
        text: f32,
        ink: RowInk,
        copy: bool,
        cx: &mut Context<Self>,
    ) -> Div {
        let muted = rgb(ink.muted);
        div()
            .flex()
            .flex_col()
            .items_start()
            .w_full()
            .child(self.render_about_version(ink, copy, cx))
            .child(row("about-publisher", rgb(ink.body)).child(label_text(&fl!(
                "about-publisher",
                name = crate::constants::WINDOW_TITLE,
                publisher = PUBLISHER
            ))))
            .child(self.about_link(
                "about-repository",
                label_text(&fl!("about-repository", url = REPOSITORY)),
                REPOSITORY,
            ))
            .child(
                row("about-summary", muted)
                    .pt(px(text * 0.4))
                    .child(label_text(&fl!("about-summary"))),
            )
            .child(row("about-upstream-credits", muted).child(label_text(&fl!(
                "about-upstream-credits",
                herdr = HERDR_NAME,
                sheprd = SHEPRD_NAME
            ))))
            .child(row("about-unaffiliated", muted).child(label_text(&fl!(
                "about-unaffiliated",
                herdr = HERDR_NAME,
                sheprd = SHEPRD_NAME
            ))))
    }

    /// The version, and the copy affordance the 1.0 route makes of it: a press
    /// copies the version alone. What came of it is said in the row's own words,
    /// which take the line they already had, so no other row moves.
    fn render_about_version(
        &self,
        ink: RowInk,
        copy: bool,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let version = crate::APP_VERSION;
        let says = match (copy, self.about.copy) {
            (true, Copy::Copied) => fl!("about-version-copied", version = version),
            (true, Copy::Failed) => fl!("about-version-copy-failed", version = version),
            _ => fl!("about-version", version = version),
        };
        let row = div()
            .id("about-version-row")
            .debug_selector(|| "about-version".into())
            .w_full()
            .text_color(rgb(ink.muted))
            .child(label_text(&says));
        if !copy {
            return row;
        }
        let focused = self.about.focused == Field::Copy;
        // The name says what happened once something has: a row that has just
        // copied the version does not keep offering to copy it.
        let announces = if self.about.copy == Copy::Idle {
            fl!("about-copy-version", version = version)
        } else {
            says.clone()
        };
        row.role(Role::Button)
            .aria_label(announces)
            .cursor_pointer()
            .when(focused, |row| {
                row.rounded(px(2.))
                    .border_1()
                    .border_color(crate::menu::accent(&self.theme))
            })
            .on_click(cx.listener(|this, _, _, cx| {
                cx.stop_propagation();
                this.copy_version(cx);
            }))
    }

    /// Worktree builds are throwaway; name the branch that produced this one.
    pub(super) fn render_about_build(&self, ink: RowInk) -> Option<Div> {
        (env!("HERDR_BUILD_WORKTREE") == "1").then(|| {
            let pr = env!("HERDR_BUILD_PR");
            div()
                .debug_selector(|| "about-build".into())
                .flex()
                .flex_col()
                .items_start()
                .w_full()
                .child(row("about-branch", rgb(ink.muted)).child(label_text(&fl!(
                    "about-branch",
                    branch = env!("HERDR_BUILD_BRANCH")
                ))))
                .when(!pr.is_empty(), |build| {
                    build.child(self.about_link(
                        "about-pr",
                        label_text(&fl!("about-pull-request", number = pr)),
                        crate::worktree_banner::pull_request_url(pr),
                    ))
                })
        })
    }

    /// The two upstream teams' own addresses.
    pub(super) fn render_about_sites(&self, text: f32) -> Div {
        div()
            .flex()
            .flex_col()
            .items_start()
            .w_full()
            .pt(px(text * 0.4))
            .child(self.about_link(
                "about-website",
                label_text(&fl!(
                    "about-upstream-team",
                    name = HERDR_NAME,
                    url = WEBSITE
                )),
                WEBSITE,
            ))
            .child(self.about_link(
                "about-upstream-repository",
                label_text(&fl!(
                    "about-upstream-team",
                    name = SHEPRD_NAME,
                    url = UPSTREAM_REPOSITORY
                )),
                UPSTREAM_REPOSITORY,
            ))
    }

    /// The fine print: this fork's copyright, and the work it stands on.
    pub(super) fn render_about_fine_print(&self, text: f32, ink: RowInk) -> Div {
        let muted = rgb(ink.muted);
        div()
            .debug_selector(|| "about-copyright".into())
            .flex()
            .flex_col()
            .items_start()
            .w_full()
            .pt(px(text * 0.4))
            .text_color(muted)
            .child(row("about-modifications", muted).child(label_text(&fl!(
                "about-modifications",
                name = crate::constants::WINDOW_TITLE,
                copyright = COPYRIGHT_YEAR,
                publisher = PUBLISHER
            ))))
            .child(
                row("about-original-copyright", muted).child(label_text(&fl!(
                    "about-original-copyright",
                    name = SHEPRD_NAME,
                    copyright = COPYRIGHT_YEAR,
                    author = AUTHOR
                ))),
            )
            .child(self.about_link(
                "about-license",
                label_text(&fl!("about-license", license = LICENSE)),
                LICENSE_URL,
            ))
            .child(self.about_link(
                "about-notices",
                label_text(&fl!("about-notices", url = NOTICE)),
                NOTICE,
            ))
    }

    /// The greetz row an NFO file signs off with: the tools this one stands
    /// on, and the catch-all every release file closes on. The three names are
    /// placeables, so the words between them are the translator's.
    pub(super) fn render_about_greets(&self, text: f32, ink: RowInk) -> Div {
        div()
            .pt(px(text * 0.4))
            .child(row("about-greets", rgb(ink.muted)).child(label_text(&fl!(
                "about-greets",
                gpui = GPUI_NAME,
                rust = RUST_NAME,
                alacritty = ALACRITTY_NAME
            ))))
    }

    /// OK, framed as a release file's own sign-off.
    ///
    /// It is the last stop of the page's keyboard, so it says so the way every
    /// other stop does: the accent ring the version row and the transport draw.
    /// OK already carries the panel's own frame, so its ring is that frame in
    /// the accent and a pixel heavier, rather than a second border beside it.
    pub(super) fn render_about_close(&self, text: f32, cx: &mut Context<Self>) -> Stateful<Div> {
        let theme = &self.theme;
        let accent = crate::menu::accent(theme);
        let focused = self.about.route == Route::Document && self.about.focused == Field::Ok;
        div()
            .id("about-close")
            .debug_selector(|| "about-close".into())
            .mt(px(text * 0.6))
            .px(px(text))
            .cursor_pointer()
            .border(px(if focused { 2. } else { 1. }))
            .border_color(if focused { accent } else { rgb(theme.active) })
            // A stop the keyboard already holds needs no hover: the ring is
            // saying where the next Enter goes.
            .when(!focused, move |ok| {
                ok.hover(move |style| style.border_color(accent))
            })
            .child(fl!("about-ok"))
            .on_click(cx.listener(|this, _, window, cx| {
                cx.stop_propagation();
                this.dismiss_menu(window, cx);
            }))
    }

    /// One row that opens a place: the whole line is the press, and the
    /// underline that appears under it says so.
    fn about_link(
        &self,
        id: &'static str,
        label: impl IntoElement,
        url: impl Into<String>,
    ) -> Stateful<Div> {
        let url = url.into();
        let accent = crate::menu::accent(&self.theme);
        // The page's keyboard says which link it is on, and the link says so
        // back: the same underline the pointer draws, held while it has the
        // keyboard.
        let focused = self.about.route == Route::Document && self.about.focused.id() == id;
        let underline = if focused {
            Hsla::from(accent)
        } else {
            transparent_black()
        };
        div()
            .id(id)
            .debug_selector(move || id.into())
            .flex_none()
            .w_full()
            .cursor_pointer()
            .text_color(accent)
            .border_b_1()
            .border_color(underline)
            .when(!focused, |link| {
                link.hover(|style| style.border_color(accent))
            })
            .aria_label(url.clone())
            .child(label)
            .on_click(move |_, _, cx| {
                cx.stop_propagation();
                cx.open_url(&url);
            })
    }
}

/// A row of the document that opens nothing.
fn row(id: &'static str, ink: Rgba) -> Div {
    div()
        .debug_selector(move || id.into())
        .w_full()
        .text_color(ink)
}

/// One row of the mark: the whole line shaped once, with a highlight over each
/// stretch of it that one bevel colour covers.
fn mark_row(row: &'static str, shade: &'static str, palette: mark::Palette) -> Div {
    let highlights = mark::runs(row, shade).into_iter().map(|(range, bevel)| {
        let color = rgb(palette.color(bevel));
        (
            range,
            HighlightStyle {
                color: Some(color.into()),
                ..Default::default()
            },
        )
    });
    div()
        .whitespace_nowrap()
        .child(StyledText::new(row).with_highlights(highlights))
}
