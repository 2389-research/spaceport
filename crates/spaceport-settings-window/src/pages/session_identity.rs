//! Session identity: the six controls of PRD PF-01, and a live preview of the
//! treatment in force at both sizes.
//!
//! This is the only place in the app that offers the feature, and it says what
//! it is: off by default, in evaluation. No other page, control, dot or menu
//! names it, and opening this page or previewing a style never turns it on.
//!
//! The page draws the values it is handed and reports what a control asked
//! for; it holds no state and writes nothing. The window owns the draft
//! (`spaceport_settings::SessionIdentityDraft`), so a control's report
//! previews: it is drawn at once and reaches the file only when the person
//! confirms, so a preview nobody confirms costs nothing.
//!
//! The preview is the window's to paint, because only a window can draw the
//! badge over a pane: `preview` is called with the values in force and answers
//! with the two sizes, or with nothing when no pane can hold one — then the
//! page draws a labelled sample instead, so the controls still show their
//! effect.

use crate::look::SettingsLook;
use crate::ui;
use gpui::{prelude::*, *};
use spaceport_i18n::message;
use spaceport_settings::catalog::{self, Entry};
use spaceport_settings::session_identity_draft::SessionIdentityChange;
use spaceport_settings::{
    ColorMode, Motion, SessionIdentity, StartingSize, Tint, Treatment, corners,
};
use spaceport_widgets::direction::Logical;
use std::rc::Rc;

/// The line above the controls, which says plainly what the feature is.
const OFF_BY_DEFAULT: &str = "settings-session-identity-off-by-default";
const PREVIEW: &str = "settings-session-identity-preview";
const PREVIEW_PANE: &str = "settings-session-identity-preview-pane";
const PREVIEW_SAMPLE: &str = "settings-session-identity-preview-sample";
const PREVIEW_SAMPLE_MARK: &str = "settings-session-identity-preview-sample-mark";
const SIZE_EXPANDED: &str = "settings-session-identity-starting-size-expanded";
const SIZE_TAB: &str = "settings-session-identity-starting-size-tab";
const COLOR_FULL: &str = "settings-session-identity-color-full";
const COLOR_MONOCHROME: &str = "settings-session-identity-color-monochrome";
const COLOR_TINTED: &str = "settings-session-identity-color-tinted";
const TINT_THEME: &str = "settings-session-identity-tint-theme";
const TINT_CUSTOM: &str = "settings-session-identity-tint-custom";
const TINT_HEX: &str = "settings-session-identity-tint-hex";
const MOTION_SYSTEM: &str = "settings-session-identity-motion-system";
const MOTION_STILL: &str = "settings-session-identity-motion-still";
const TREATMENT_PREVIOUS: &str = "settings-session-identity-treatment-previous";
const TREATMENT_NEXT: &str = "settings-session-identity-treatment-next";
const CONFIRM: &str = "settings-session-identity-confirm";
const FAILED: &str = "settings-session-identity-failed";
const RETRY: &str = "settings-session-identity-retry";

/// Every id this module names, so a test can check each is a message.
#[cfg(test)]
pub(crate) const MESSAGE_IDS: &[&str] = &[
    COLOR_FULL,
    COLOR_MONOCHROME,
    COLOR_TINTED,
    CONFIRM,
    FAILED,
    MOTION_STILL,
    MOTION_SYSTEM,
    OFF_BY_DEFAULT,
    PREVIEW,
    PREVIEW_PANE,
    PREVIEW_SAMPLE,
    PREVIEW_SAMPLE_MARK,
    RETRY,
    SIZE_EXPANDED,
    SIZE_TAB,
    TINT_CUSTOM,
    TINT_HEX,
    TINT_THEME,
    TREATMENT_NEXT,
    TREATMENT_PREVIOUS,
];

/// The size the page draws a sample badge at, as wide and as tall as the real
/// one would be, so the size control's effect is visible either way.
const SAMPLE_EXPANDED: (f32, f32) = (132., 44.);
const SAMPLE_TAB: (f32, f32) = (132., 28.);
/// The colour a custom tint starts at when the person picks one: dye R=1 of
/// PRD §15's table, `#4544EE`, which is a colour the treatments already use.
const CUSTOM_TINT: u32 = 0x45_44EE;

/// What a control on the Session identity page asks the window to do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Report {
    /// A control previewed a value: drawn at once, written only on confirm.
    Preview(SessionIdentityChange),
    /// Enter, or the Keep changes control.
    Confirm,
    /// The refused write's own values, asked for again.
    Retry,
    /// The custom tint's hex text was clicked: the window opens its field.
    TypeTint,
}

/// The values one render draws.
pub struct Values {
    /// The values in the file: the Custom tint option keeps that colour, so
    /// previewing Theme accent never rewrites a stored one.
    pub committed: SessionIdentity,
    /// Whether the last confirm was refused, so the page offers a retry.
    pub failed: bool,
    /// What to draw: the draft while it previews, else the file's values.
    pub identity: SessionIdentity,
}

/// The badge at both sizes, painted by the window from the values in force.
pub struct Preview {
    pub expanded: AnyElement,
    pub tab: AnyElement,
}

type OnReport = dyn Fn(Report, &mut Window, &mut App);

/// The Session identity page: what the feature is, the preview, then the six
/// controls. `preview` paints the two sizes, or answers none and the page draws
/// its own labelled samples; `hex_input` is the window's field for a custom
/// tint's hex the person is typing.
pub fn session_identity(
    look: SettingsLook<'_>,
    values: Values,
    preview: impl Fn(&SessionIdentity) -> Option<Preview>,
    hex_input: impl Fn() -> Option<(AnyElement, bool)>,
    on_report: impl Fn(Report, &mut Window, &mut App) + 'static,
) -> Div {
    let on_report: Rc<OnReport> = Rc::new(on_report);
    let identity = values.identity;
    let painted = preview(&identity);
    div()
        .flex()
        .flex_col()
        .child(ui::note(look, message(OFF_BY_DEFAULT, &[])).pb(px(4.)))
        .child(preview_section(look, &identity, painted))
        .child(enabled_row(look, &identity, &on_report))
        .child(treatment_row(look, &identity, &on_report))
        .child(choice_row(
            look,
            &catalog::IDENTITY_STARTING_SIZE,
            &[
                (StartingSize::Expanded, SIZE_EXPANDED),
                (StartingSize::Tab, SIZE_TAB),
            ],
            identity.starting_size,
            SessionIdentityChange::StartingSize,
            &on_report,
        ))
        .child(choice_row(
            look,
            &catalog::IDENTITY_COLOR,
            &[
                (ColorMode::Full, COLOR_FULL),
                (ColorMode::Monochrome, COLOR_MONOCHROME),
                (ColorMode::Tinted, COLOR_TINTED),
            ],
            identity.color_mode,
            SessionIdentityChange::ColorMode,
            &on_report,
        ))
        .child(tint_row(
            look,
            &identity,
            &values.committed,
            &hex_input,
            &on_report,
        ))
        .child(choice_row(
            look,
            &catalog::IDENTITY_MOTION,
            &[
                (Motion::System, MOTION_SYSTEM),
                (Motion::Still, MOTION_STILL),
            ],
            identity.motion,
            SessionIdentityChange::Motion,
            &on_report,
        ))
        .child(save_row(look, values.failed, &on_report))
}

/// The preview's heading and the two sizes it shows: painted by the window, or
/// drawn here as labelled samples.
fn preview_section(
    look: SettingsLook<'_>,
    identity: &SessionIdentity,
    painted: Option<Preview>,
) -> Div {
    let (expanded, tab, line) = match painted {
        Some(preview) => (preview.expanded, preview.tab, message(PREVIEW_PANE, &[])),
        None => (
            sample(look, identity, SAMPLE_EXPANDED),
            sample(look, identity, SAMPLE_TAB),
            message(PREVIEW_SAMPLE, &[]),
        ),
    };
    div()
        .flex()
        .flex_col()
        .gap(px(6.))
        .pt(px(14.))
        .child(ui::section(look, &message(PREVIEW, &[]), None))
        .child(
            div()
                .row()
                .items_end()
                .gap(px(18.))
                .p(px(12.))
                .rounded(px(corners::CONTROL))
                .border_1()
                .border_color(rgb(look.active))
                .bg(rgb(look.background))
                .child(labelled(look, expanded, message(SIZE_EXPANDED, &[])))
                .child(labelled(look, tab, message(SIZE_TAB, &[]))),
        )
        .child(ui::note(look, line))
}

/// One size under its name.
fn labelled(look: SettingsLook<'_>, badge: AnyElement, name: String) -> Div {
    div()
        .flex()
        .flex_col()
        .items_center()
        .gap(px(6.))
        .child(badge)
        .child(
            div()
                .text_size(look.text(10.))
                .text_color(rgb(look.muted))
                .child(name),
        )
}

/// A stand-in for a badge no pane can hold: the treatment's stable ID on a
/// plate, marked as a sample.
fn sample(look: SettingsLook<'_>, identity: &SessionIdentity, size: (f32, f32)) -> AnyElement {
    div()
        .debug_selector(|| "identity-preview-sample".into())
        .w(px(size.0))
        .h(px(size.1))
        .row()
        .items_center()
        .justify_center()
        .gap(px(6.))
        .rounded(px(corners::SMALL))
        .border_1()
        .border_color(rgb(look.muted))
        .bg(rgb(look.surface))
        .text_size(look.text(11.))
        .text_color(rgb(look.subtext()))
        .child(treatment_label(identity.treatment))
        .child(message(PREVIEW_SAMPLE_MARK, &[]))
        .into_any_element()
}

/// Show identity: a switch, off until a person turns it on.
fn enabled_row(
    look: SettingsLook<'_>,
    identity: &SessionIdentity,
    on_report: &Rc<OnReport>,
) -> impl IntoElement {
    let on_report = on_report.clone();
    let enabled = identity.enabled;
    ui::row(look, &catalog::IDENTITY_ENABLED)
        .tag(ui::Source::Spaceport)
        .switch(
            ui::toggle(&look, "identity-enabled-toggle", enabled, true).on_click(
                move |_, window, cx| {
                    on_report(
                        Report::Preview(SessionIdentityChange::Show(!enabled)),
                        window,
                        cx,
                    );
                },
            ),
        )
}

/// Treatment: its stable ID between two step controls, each of which previews
/// the neighbouring treatment.
fn treatment_row(
    look: SettingsLook<'_>,
    identity: &SessionIdentity,
    on_report: &Rc<OnReport>,
) -> impl IntoElement {
    let current = identity.treatment;
    ui::row(look, &catalog::IDENTITY_TREATMENT)
        .tag(ui::Source::Spaceport)
        .control(step(
            look,
            "identity-treatment-previous",
            "−",
            TREATMENT_PREVIOUS,
            Report::Preview(SessionIdentityChange::Treatment(stepped(current, -1))),
            on_report,
        ))
        .control(
            div()
                .debug_selector(|| "identity-treatment-value".into())
                .min_w(px(28.))
                .row()
                .justify_center()
                .text_size(look.text(12.))
                .child(treatment_label(current)),
        )
        .control(step(
            look,
            "identity-treatment-next",
            "+",
            TREATMENT_NEXT,
            Report::Preview(SessionIdentityChange::Treatment(stepped(current, 1))),
            on_report,
        ))
}

/// A step control: a glyph a person clicks, named for a reader by its message.
fn step(
    look: SettingsLook<'_>,
    id: &'static str,
    glyph: &'static str,
    name: &'static str,
    report: Report,
    on_report: &Rc<OnReport>,
) -> Stateful<Div> {
    let on_report = on_report.clone();
    div()
        .id(id)
        .debug_selector(move || id.to_string())
        .role(Role::Button)
        .aria_label(message(name, &[]))
        .size(px(22.))
        .row()
        .items_center()
        .justify_center()
        .rounded(px(corners::SMALL))
        .border_1()
        .border_color(rgb(look.active))
        .bg(rgb(look.surface))
        .text_size(look.text(12.))
        .child(glyph)
        .cursor_pointer()
        .hover(|el| el.border_color(rgb(look.muted)))
        .on_click(move |_, window, cx| on_report(report, window, cx))
}

/// The treatment a step from `treatment` lands on, wrapping at the ends of the
/// 1–75 range. An arrow key previews through this, and writes nothing.
pub fn stepped(treatment: Treatment, step: i8) -> Treatment {
    let span = i16::from(Treatment::MAX - Treatment::MIN) + 1;
    let from = i16::from(treatment.id() - Treatment::MIN) + i16::from(step);
    u8::try_from(from.rem_euclid(span))
        .ok()
        .and_then(|offset| Treatment::new(Treatment::MIN + offset))
        .unwrap_or(treatment)
}

/// The treatment's stable ID as the file names it, two digits wide.
fn treatment_label(treatment: Treatment) -> String {
    format!("{:02}", treatment.id())
}

/// A row of choices: each option is a segment, and picking one previews it.
fn choice_row<T: Copy + PartialEq + 'static>(
    look: SettingsLook<'_>,
    entry: &Entry,
    options: &[(T, &'static str)],
    selected: T,
    change: fn(T) -> SessionIdentityChange,
    on_report: &Rc<OnReport>,
) -> impl IntoElement {
    let on_report = on_report.clone();
    let labels = options
        .iter()
        .map(|(value, name)| (*value, message(name, &[])))
        .collect::<Vec<_>>();
    ui::row(look, entry)
        .tag(ui::Source::Spaceport)
        .control(ui::segmented(
            look,
            entry.id,
            &labels,
            Some(selected),
            true,
            move |picked, window, cx| {
                on_report(Report::Preview(change(picked)), window, cx);
            },
        ))
}

/// Tint source: the theme's accent, or a colour of the person's own, which
/// this page shows and lets them type as sRGB hex.
fn tint_row(
    look: SettingsLook<'_>,
    identity: &SessionIdentity,
    committed: &SessionIdentity,
    hex_input: &dyn Fn() -> Option<(AnyElement, bool)>,
    on_report: &Rc<OnReport>,
) -> impl IntoElement {
    let tint = identity.tint;
    // While a custom tint is shown the Custom option carries that colour, so
    // the segment stays highlighted after a typed value differs from the
    // stored one; when Theme is shown it stands for the colour the file holds
    // (not the fixed default), so previewing Theme accent and picking Custom
    // gives the stored colour back instead of replacing it.
    let custom = match (tint, committed.tint) {
        (Tint::Custom(color), _) | (Tint::Theme, Tint::Custom(color)) => color,
        (Tint::Theme, Tint::Theme) => CUSTOM_TINT,
    };
    let options = [
        (Tint::Theme, message(TINT_THEME, &[])),
        (Tint::Custom(custom), message(TINT_CUSTOM, &[])),
    ];
    let picked = on_report.clone();
    let row = ui::row(look, &catalog::IDENTITY_TINT)
        .tag(ui::Source::Spaceport)
        .control(ui::segmented(
            look,
            catalog::IDENTITY_TINT.id,
            &options,
            Some(tint),
            true,
            move |choice, window, cx| {
                picked(
                    Report::Preview(SessionIdentityChange::Tint(choice)),
                    window,
                    cx,
                );
            },
        ));
    match tint {
        Tint::Theme => row,
        // The colour itself, as a swatch and the hex the file stores, which a
        // click opens the window's field to type.
        Tint::Custom(color) => {
            let edit = on_report.clone();
            let typed = hex_input();
            let hex = match typed {
                // A typed colour that does not parse keeps the field,
                // outlined.
                Some((input, invalid)) => div()
                    .debug_selector(|| "identity-tint-hex".into())
                    .w(px(72.))
                    .flex_none()
                    .text_size(look.text(11.))
                    .text_color(rgb(look.subtext()))
                    .rounded(px(corners::SMALL))
                    .border_1()
                    .border_color(rgb(if invalid {
                        look.ink(0xd45b5b)
                    } else {
                        look.active
                    }))
                    .child(input)
                    .into_any_element(),
                None => div()
                    .id("identity-tint-hex-text")
                    .debug_selector(|| "identity-tint-hex".into())
                    .w(px(72.))
                    .flex_none()
                    .text_size(look.text(11.))
                    .text_color(rgb(look.subtext()))
                    .role(Role::Button)
                    .aria_label(message(TINT_HEX, &[]))
                    .cursor_pointer()
                    .on_click(move |_, window, cx| {
                        edit(Report::TypeTint, window, cx);
                    })
                    .child(format!("#{color:06x}"))
                    .into_any_element(),
            };
            row.control(
                div()
                    .debug_selector(|| "identity-tint-swatch".into())
                    .size(px(16.))
                    .rounded(px(corners::SMALL))
                    .bg(rgb(color)),
            )
            .control(hex)
        }
    }
}

/// The last row: the Keep changes control, or the refused write's Retry.
fn save_row(look: SettingsLook<'_>, failed: bool, on_report: &Rc<OnReport>) -> impl IntoElement {
    let retried = on_report.clone();
    let confirmed = on_report.clone();
    div()
        .row()
        .items_center()
        .gap(px(10.))
        .pt(px(16.))
        .when(failed, |row| {
            row.child(ui::note(look, message(FAILED, &[]))).child(
                ui::button(&look, "identity-retry", message(RETRY, &[]), true)
                    .on_click(move |_, window, cx| retried(Report::Retry, window, cx)),
            )
        })
        .when(!failed, |row| {
            row.child(
                ui::button(&look, "identity-confirm", message(CONFIRM, &[]), true)
                    .on_click(move |_, window, cx| confirmed(Report::Confirm, window, cx)),
            )
        })
}

#[cfg(test)]
mod tests;
