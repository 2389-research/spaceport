//! The Demo Disk's case: the pale plate the About box is drawn in, its title
//! bar, the recessed screen well holding one captured still, the scroller rule
//! band, and the measurements PRD #1318 §3 fixes for all of them.
//!
//! The case is a palette of its own, not the window theme's: PRD §1's Stable
//! Frame Rule says nothing around the screen takes a colour from what is shown
//! inside it, so a theme change moves the credits below the case and not the
//! case. [`Case`] is the one place PRD §3's numbers live, resolved once per
//! frame from the viewport; [`Bevel`] is the one place PRD §2.4's three
//! elevation states live.
//!
//! The still, and how it was captured, are [`still`]'s.

use super::still;
use super::transport::{self, Button};
use crate::{SpaceportWindow, i18n::fl, menu::Page};
use gpui::{prelude::*, *};

/// The narrowest the box draws: `min-width: min(96vw, 340px)`.
const LEAST: f32 = 340.;
/// The width the box never passes: `min(976px, …)`.
const WIDTH_CAP: f32 = 976.;
/// The share of the viewport the box may take: `96vw`.
const SHARE: f32 = 0.96;
/// The case's own chrome, counted in the width formula: padding, title bar,
/// screen border and one footer row.
const CHROME: f32 = 130.;
/// `480 / 292`: the stage plus the scroller, so a height-starved window
/// scales the whole frame instead of cropping the picture.
const RATIO: f32 = 1.64;
/// Up to this viewport width the box fills `96vw` and its type steps down.
const COMPACT_WIDTH: f32 = 540.;
/// Up to this viewport width, or this height, the footer wraps.
const WRAP_WIDTH: f32 = 790.;
const WRAP_HEIGHT: f32 = 565.;
/// In landscape up to this height the box keeps one row: PRD §3's own
/// portrait of the smallest layout.
const LANDSCAPE_HEIGHT: f32 = 440.;
const LANDSCAPE_CAP: f32 = 560.;
const LANDSCAPE_CHROME: f32 = 118.;
const LANDSCAPE_RATIO: f32 = 1.63;
const LANDSCAPE_LEAST: f32 = 325.;

// PRD #1318 §2.1: the twelve tokens `DESIGN.md` publishes, verbatim. The case
// paints the eleven it uses; the music latch arrives with slice 6.
// keep-sorted start
pub(in crate::about) const CASE: u32 = 0xbdbbcf;
pub(in crate::about) const COUNTER_PINK: u32 = 0xff94ce;
pub(in crate::about) const FOCUS_PINK: u32 = 0xff48b0;
pub(in crate::about) const HOVER: u32 = 0xdcd9ea;
pub(in crate::about) const INK: u32 = 0x181629;
pub(in crate::about) const LIT: u32 = 0xf4f3ff;
pub(in crate::about) const LO: u32 = 0x696781;
#[allow(dead_code, reason = "2026-12-18: slice 6 paints the music latch")]
pub(in crate::about) const MUSIC_MINT: u32 = 0x94f3d6;
pub(in crate::about) const PRESSED: u32 = 0xa7a4c0;
pub(in crate::about) const READOUT: u32 = 0xf9f4ff;
pub(in crate::about) const TITLE_VIOLET: u32 = 0x55319c;
pub(in crate::about) const WELL: u32 = 0x16132d;
// keep-sorted end

// PRD #1318 §2.1's second table: the colours only `shell.html` carries, which
// a port that reads the token file alone cannot build the frame without.
// keep-sorted start
/// The pressed bevel's light edge, and every well's: `#f4f2ff`.
pub(in crate::about) const BUTTON_LIGHT: u32 = 0xf4f2ff;
/// The pressed bevel's shade edge, on the top and left.
pub(in crate::about) const BUTTON_SHADE: u32 = 0x64617b;
/// The picker caret, `#dbd1ff`.
pub(in crate::about) const CARET: u32 = 0xdbd1ff;
/// The one exterior shadow the design allows.
const CAST: u32 = 0x020008bc;
/// The plate's own shade, bottom and right.
pub(in crate::about) const DIALOG_SHADE: u32 = 0x54536d;
/// The wells' own shade edges: the picker's `#605d77`, the screen's
/// `#535267 #edecff #edecff #535267`.
pub(in crate::about) const PICKER_SHADE: u32 = 0x605d77;
pub(in crate::about) const SCREEN_DARK: u32 = 0x535267;
pub(in crate::about) const SCREEN_GROUND: u32 = 0x06041c;
pub(in crate::about) const SCREEN_LIGHT: u32 = 0xedecff;
/// The scroller band: its rules `#714296` over `#0a0619`.
pub(in crate::about) const STRIP_GROUND: u32 = 0x0a0619;
pub(in crate::about) const STRIP_RULE: u32 = 0x714296;
/// The title bar's gradient, ends: `#342176 → #55319c → #292063`.
pub(in crate::about) const TITLE_END: u32 = 0x292063;
pub(in crate::about) const TITLE_START: u32 = 0x342176;
/// The title bar's vent strip: `#9484d0` on `#392378`.
pub(in crate::about) const VENT_GROUND: u32 = 0x392378;
pub(in crate::about) const VENT_LINE: u32 = 0x9484d0;
/// The picker well under the pointer: `#32245f`.
pub(in crate::about) const WELL_HOVER: u32 = 0x32245f;
// keep-sorted end

/// A surface's bevel: the colour the light lands on, the one it leaves in
/// shade, the face between them, and which pair of edges the light is on.
///
/// PRD §2.4 lights the top and left of a raised surface and reverses exactly
/// that when it is pressed; wells carry that reversed bevel too. So the
/// direction is the state's, not the painter's: [`Bevel::start`] and
/// [`Bevel::end`] resolve it once.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::about) struct Bevel {
    /// The face between the two bands.
    pub(in crate::about) face: u32,
    /// The colour the light leaves.
    pub(in crate::about) light: u32,
    /// Whether the light lands on the top and left edges rather than the
    /// bottom and right.
    pub(in crate::about) raised: bool,
    /// The colour the light falls on.
    pub(in crate::about) shade: u32,
}

impl Bevel {
    /// A transport button at rest, and the title bar's close button.
    pub(in crate::about) const RAISED: Self = Self {
        face: CASE,
        light: LIT,
        raised: true,
        shade: LO,
    };
    /// A button held down, or latched on: the same edges reversed, and a face
    /// sunk to `pressed`.
    pub(in crate::about) const PRESSED: Self = Self {
        face: PRESSED,
        light: BUTTON_LIGHT,
        raised: false,
        shade: BUTTON_SHADE,
    };
    /// The plate itself: raised, in the case's own darker shade, and the only
    /// surface that casts an exterior shadow.
    pub(in crate::about) const PLATE: Self = Self {
        face: CASE,
        light: LIT,
        raised: true,
        shade: DIALOG_SHADE,
    };
    /// The scene picker's well.
    pub(in crate::about) const WELL: Self = Self {
        face: WELL,
        light: BUTTON_LIGHT,
        raised: false,
        shade: PICKER_SHADE,
    };
    /// The screen's well, which the shell draws as a two-pixel border.
    pub(in crate::about) const SCREEN: Self = Self {
        face: SCREEN_GROUND,
        light: SCREEN_LIGHT,
        raised: false,
        shade: SCREEN_DARK,
    };

    /// The colour of the top and left edge.
    pub(in crate::about) fn start(self) -> u32 {
        if self.raised { self.light } else { self.shade }
    }

    /// The colour of the bottom and right edge.
    pub(in crate::about) fn end(self) -> u32 {
        if self.raised { self.shade } else { self.light }
    }
}

/// The two bands a bevel paints, as inset shadows: one `EDGE` pixels wide
/// along the top and left, its opposite along the bottom and right.
pub(in crate::about) fn bands(bevel: Bevel) -> Vec<BoxShadow> {
    let band = |offset: f32, color: u32| BoxShadow {
        color: rgb(color).into(),
        offset: point(px(offset), px(offset)),
        blur_radius: px(0.),
        spread_radius: px(0.),
        inset: true,
    };
    vec![
        band(Case::EDGE, bevel.start()),
        band(-Case::EDGE, bevel.end()),
    ]
}

/// The plate's bands, and the one exterior shadow the design allows.
pub(in crate::about) fn plate_bands() -> Vec<BoxShadow> {
    let mut shadows = bands(Bevel::PLATE);
    shadows.push(BoxShadow {
        color: rgba(CAST).into(),
        offset: point(px(0.), px(24.)),
        blur_radius: px(68.),
        spread_radius: px(0.),
        inset: false,
    });
    shadows
}

/// The case's measurements at one viewport: how wide the plate is, which of PRD
/// §3's responsive states it is in, and every number the box lays out against.
///
/// The three states are not exclusive, as the stylesheet's media queries are
/// not: a 500 px wide window wraps *and* steps its type down, and a short
/// landscape one overrides both. So each number resolves them in the order the
/// shell's own rules do, and the flags stay readable for a test to name.
#[derive(Clone, Copy, Debug)]
pub(in crate::about) struct Case {
    /// Whether the viewport is at most [`COMPACT_WIDTH`] wide: the type steps
    /// down and the box takes `96vw`.
    pub(in crate::about) compact: bool,
    /// Whether the viewport is landscape and at most [`LANDSCAPE_HEIGHT`] tall:
    /// one row, no count.
    pub(in crate::about) landscape: bool,
    /// The plate's outer width, before its own padding.
    pub(in crate::about) plate: Pixels,
    /// Whether the viewport asks the footer to wrap.
    pub(in crate::about) wrap: bool,
}

impl Case {
    /// The bevel's width, in pixels.
    pub(in crate::about) const EDGE: f32 = 2.;
    /// The case's margin around everything inside it: `frame`.
    pub(in crate::about) const PADDING: f32 = 6.;
    /// The title bar's height.
    pub(in crate::about) const TITLE_BAR: f32 = 34.;
    /// The close button's height and least width.
    pub(in crate::about) const CLOSE_HEIGHT: f32 = 27.;
    pub(in crate::about) const CLOSE_WIDTH: f32 = 30.;
    /// The screen well's border, and the room it keeps under the title bar.
    pub(in crate::about) const SCREEN_BORDER: f32 = 2.;
    pub(in crate::about) const SCREEN_MARGIN: f32 = 5.;
    /// The scroller band: its height, and the rules above and below it.
    pub(in crate::about) const STRIP: f32 = 22.;
    pub(in crate::about) const STRIP_RULE: f32 = 2.;
    /// A transport button's height, the picker's least width, and the gap
    /// between two buttons of one group: `group`.
    pub(in crate::about) const TRANSPORT: f32 = 38.;
    pub(in crate::about) const PICKER: f32 = 236.;
    pub(in crate::about) const GROUP: f32 = 4.;
    /// The icons every button draws, at the size the shell draws them.
    pub(in crate::about) const ICON: f32 = 20.;
    /// The keyboard's ring: `outline:2px solid #ff48b0; outline-offset:1px`.
    pub(in crate::about) const FOCUS: f32 = 2.;
    pub(in crate::about) const FOCUS_OFFSET: f32 = 1.;
    /// The three type styles: the title above the control size, the count
    /// below it.
    pub(in crate::about) const TITLE_SIZE: f32 = 16.;

    /// The case laid out in `viewport`.
    pub(in crate::about) fn of(viewport: Size<Pixels>) -> Self {
        let (width, height) = (f32::from(viewport.width), f32::from(viewport.height));
        let landscape = height <= LANDSCAPE_HEIGHT && width > height;
        let compact = width <= COMPACT_WIDTH;
        let wrap = width <= WRAP_WIDTH || height <= WRAP_HEIGHT;
        let plate = if landscape {
            LANDSCAPE_CAP
                .min(width * SHARE)
                .min((height - LANDSCAPE_CHROME) * LANDSCAPE_RATIO)
        } else if compact {
            width * SHARE
        } else {
            WIDTH_CAP.min(width * SHARE).min((height - CHROME) * RATIO)
        };
        let least = width * SHARE;
        let least = least.min(if landscape { LANDSCAPE_LEAST } else { LEAST });
        Self {
            compact,
            landscape,
            plate: px(plate.max(least).max(1.)),
            wrap,
        }
    }

    /// The still's box: the stage the well holds, 16:9 in the plate's own
    /// width, so the artwork is never cropped.
    pub(in crate::about) fn stage(&self) -> Size<Pixels> {
        let width = f32::from(self.plate) - 2. * Self::PADDING - 2. * Self::SCREEN_BORDER;
        let width = width.max(1.);
        size(
            px(width),
            px(width * still::SOURCE_HEIGHT / still::SOURCE_WIDTH),
        )
    }

    /// How much room one source pixel of the still is drawn in: exactly two
    /// at the 976 px cap, which is what the reference's "960 × 540" means.
    #[cfg(test)]
    pub(in crate::about) fn scale(&self) -> f32 {
        f32::from(self.stage().width) / still::SOURCE_WIDTH
    }

    /// The size every control is set in: 15 px, and 14 px at `96vw`.
    pub(in crate::about) fn control_size(&self) -> f32 {
        if self.compact { 14. } else { 15. }
    }

    /// The size the two-digit count is set in: 14 px, and 12 px below 540.
    pub(in crate::about) fn count_size(&self) -> f32 {
        if self.compact { 12. } else { 14. }
    }

    /// The size the picker's own line is set in: the control size it
    /// inherits, stepped to 13 px below 540 and 12 px in a short landscape
    /// window.
    pub(in crate::about) fn picker_size(&self) -> f32 {
        if self.landscape {
            12.
        } else if self.compact {
            13.
        } else {
            self.control_size()
        }
    }

    /// A button's least width: 42 px, 36 px wrapped, 31 px in landscape.
    pub(in crate::about) fn button_width(&self) -> f32 {
        if self.landscape {
            31.
        } else if self.wrap {
            36.
        } else {
            42.
        }
    }

    /// The room a button keeps beside its icon: `0 10px`, `0 8px` wrapped,
    /// `5px` in landscape.
    pub(in crate::about) fn button_padding(&self) -> f32 {
        if self.landscape {
            5.
        } else if self.wrap {
            8.
        } else {
            10.
        }
    }

    /// The picker's own inset: `0 12px`, `7px` below 540, `5px` in landscape.
    pub(in crate::about) fn picker_padding(&self) -> f32 {
        if self.landscape {
            5.
        } else if self.compact {
            7.
        } else {
            12.
        }
    }

    /// The room between the picker's count, name and caret.
    pub(in crate::about) fn picker_gap(&self) -> f32 {
        if self.compact {
            6.
        } else if self.wrap {
            8.
        } else {
            12.
        }
    }

    /// The gap between the scene group and the playback group: `footer`.
    pub(in crate::about) fn footer_gap(&self) -> f32 {
        if self.landscape {
            4.
        } else if self.wrap {
            6.
        } else {
            10.
        }
    }

    /// The footer's inset from the plate's sides: `padding:7px 3px 2px`, and
    /// none in landscape.
    pub(in crate::about) fn footer_inset(&self) -> f32 {
        if self.landscape { 0. } else { 3. }
    }

    /// Whether the footer wraps onto a second row, which a short landscape
    /// window overrides back to one.
    pub(in crate::about) fn wraps(&self) -> bool {
        self.wrap && !self.landscape
    }

    /// Whether the picker takes the slack of its row instead of 236 px.
    pub(in crate::about) fn picker_flexes(&self) -> bool {
        self.wraps()
    }

    /// Whether the two-digit count is drawn: landscape hides it, and the
    /// picker's own line still says which scene it holds.
    pub(in crate::about) fn counts(&self) -> bool {
        !self.landscape
    }

    /// Whether the picker's caret is drawn: landscape loses it.
    pub(in crate::about) fn caret(&self) -> bool {
        !self.landscape
    }

    /// Whether the playback group takes a row of its own.
    pub(in crate::about) fn aux_full(&self) -> bool {
        self.compact && !self.landscape
    }
}

impl SpaceportWindow {
    /// The Demo Disk's case: the plate, its title bar, the screen well with its
    /// one still, and the transport. The credits the box already carried stay
    /// outside it, under the plate, in the About document's own space until the
    /// content slice gives this one its release block (PRD #1318 §15's third
    /// decision).
    pub(super) fn render_about_case(&self, case: Case, cx: &mut Context<Self>) -> Div {
        let strip = (!self.about_controls.cleaned()).then(|| self.render_screen_strip());
        div()
            .debug_selector(|| "about-disk".into())
            .flex()
            .flex_col()
            .flex_none()
            .w(case.plate)
            .p(px(Case::PADDING))
            .bg(rgb(CASE))
            .shadow(plate_bands())
            .child(self.render_title_bar(cx))
            .child(
                div()
                    .debug_selector(|| "about-disk-screen".into())
                    .mt(px(Case::SCREEN_MARGIN))
                    .p(px(Case::SCREEN_BORDER))
                    .bg(rgb(SCREEN_GROUND))
                    .shadow(bands(Bevel::SCREEN))
                    .overflow_hidden()
                    .child(self.render_stage(&case))
                    .children(strip),
            )
            .child(self.render_transport(&case, cx))
    }

    /// The title bar: the three-stop violet band, and its one row over it.
    fn render_title_bar(&self, cx: &mut Context<Self>) -> Div {
        div()
            .debug_selector(|| "about-disk-title".into())
            .relative()
            .h(px(Case::TITLE_BAR))
            .w_full()
            .child(gradient(TITLE_START, TITLE_VIOLET, false))
            .child(gradient(TITLE_VIOLET, TITLE_END, true))
            .child(self.render_title_row(cx))
    }

    /// The title bar's one row: the disk mark, what this box is, the vents
    /// that take the slack, and the close button.
    fn render_title_row(&self, cx: &mut Context<Self>) -> Div {
        let size = Case::TITLE_SIZE;
        div()
            .relative()
            .flex()
            .items_center()
            .gap(px(10.))
            .h_full()
            .pl(px(9.))
            .pr(px(3.))
            .child(crate::icons::icon(
                "icons/about-disk-title.svg",
                Case::ICON,
                0xffffff,
            ))
            .child(
                div()
                    .debug_selector(|| "about-disk-title-text".into())
                    .whitespace_nowrap()
                    .text_size(px(size))
                    .line_height(px(size * 1.25))
                    .text_color(rgb(0xffffff))
                    .child(spaceport_menu::page_title::name(Page::About)),
            )
            .child(vents())
            .child(self.render_close(cx))
    }

    /// The close button: the same bevel and hover as a transport button, in
    /// the title bar's own 27 px.
    fn render_close(&self, cx: &mut Context<Self>) -> AnyElement {
        let keys = &self.about_controls.keys;
        transport::button(
            Button {
                bevel: Bevel::RAISED,
                height: Case::CLOSE_HEIGHT,
                icon: "icons/about-disk-close.svg",
                id: "about-disk-close",
                label: fl!("about-close").into(),
                least: Case::CLOSE_WIDTH,
                padding: 0.,
                size: Case::ICON,
            },
            &keys.close,
        )
        .on_click(cx.listener(|this, _, window, cx| this.dismiss_menu(window, cx)))
        .into_any_element()
    }

    /// The well's picture: one captured still, `Contain` in a 16:9 box, so it
    /// is never stretched and the well's border clips rather than crops it.
    fn render_stage(&self, case: &Case) -> impl IntoElement {
        let stage = case.stage();
        div()
            .id("about-disk-stage")
            .debug_selector(|| "about-disk-stage".into())
            .role(Role::Image)
            .aria_label(fl!("about-stage"))
            .w_full()
            .h(stage.height)
            .child(
                img(still::image())
                    .debug_selector(|| "about-disk-still".into())
                    .w_full()
                    .h_full()
                    .object_fit(ObjectFit::Contain),
            )
    }

    /// The scroller band under the picture: the 480 × 22 strip's rules, with
    /// nothing between them until slice 5 paints the greetings.
    fn render_screen_strip(&self) -> Div {
        div()
            .debug_selector(|| "about-disk-strip".into())
            .w_full()
            .h(px(Case::STRIP + 2. * Case::STRIP_RULE))
            .bg(rgb(STRIP_GROUND))
            .border_t(px(Case::STRIP_RULE))
            .border_b(px(Case::STRIP_RULE))
            .border_color(rgb(STRIP_RULE))
    }
}

/// Half of the title bar's three-stop gradient, in the half `right` names.
fn gradient(from: u32, to: u32, right: bool) -> Div {
    let half = div()
        .absolute()
        .top_0()
        .h_full()
        .w(relative(0.5))
        .bg(linear_gradient(
            90.,
            linear_color_stop(rgb(from), 0.),
            linear_color_stop(rgb(to), 1.),
        ));
    if right { half.right_0() } else { half.left_0() }
}

/// The vent strip: a one-pixel light line every three, taking the slack
/// between the title and the close button.
fn vents() -> impl IntoElement {
    div().flex_1().h(px(15.)).bg(rgb(VENT_GROUND)).child(
        canvas(
            |_, _, _| (),
            |bounds, _, window, _| {
                let mut top = px(0.);
                while top < bounds.size.height {
                    window.paint_quad(fill(
                        Bounds {
                            origin: point(bounds.left(), bounds.top() + top),
                            size: size(bounds.size.width, px(1.)),
                        },
                        rgb(VENT_LINE),
                    ));
                    top += px(3.);
                }
            },
        )
        .absolute()
        .inset_0(),
    )
}
