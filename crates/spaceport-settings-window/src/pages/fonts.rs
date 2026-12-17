//! Fonts: one family and size per face, then a live specimen of the face in
//! use.
//!
//! The page draws the family and the size it is handed for each face, and the
//! specimen of the face in use in the font and size it is handed; the family
//! picker over the window is drawn here too, from the families the window
//! filtered. What a control asks for — the family picker, a size field's
//! change, that field's text, or the family picked — it reports through
//! `on_report`; the window owns the families its search left, the field being
//! typed into, the row its keys step to and every save.

use crate::look::SettingsLook;
use crate::ui::{self, Editing, Look, Number, NumberChange, Unit};
use gpui::{prelude::*, *};
use spaceport_i18n::{fl, message};
use spaceport_settings::catalog::{self, Entry};
use spaceport_settings::fields::{NumberField, face_message};
use spaceport_settings::{FONT_SIZE_RANGE, FontConfig, FontFace, corners};
use spaceport_widgets::direction::Logical;
use spaceport_widgets::fonts::StyledFont;
use std::rc::Rc;

pub mod picker;

/// The message naming the section of the faces' rows.
const FACES_SECTION: &str = "settings-fonts-section-faces";
/// The message on the button that gives every face one family.
const USE_ONE: &str = "settings-fonts-use-one";
/// The message naming the platform's own interface font, which is what a
/// family of `.SystemUIFont` is.
const SYSTEM_FONT: &str = "settings-fonts-system-font";
/// The message titling each face's specimen.
const SPECIMEN_SIDEBAR: &str = "settings-fonts-specimen-sidebar";
const SPECIMEN_TABS: &str = "settings-fonts-specimen-tabs";
const SPECIMEN_TERMINAL: &str = "settings-fonts-specimen-terminal";
const SPECIMEN_UI: &str = "settings-fonts-specimen-ui";

/// Every face the page draws a row for, in the order it lists them, with the
/// message naming it.
pub const FACES: [(FontFace, &str); 4] = [
    (FontFace::Terminal, face_message(FontFace::Terminal)),
    (FontFace::Sidebar, face_message(FontFace::Sidebar)),
    (FontFace::Tabs, face_message(FontFace::Tabs)),
    (FontFace::Ui, face_message(FontFace::Ui)),
];

/// Every id this module names, so a test can check each is a message.
#[cfg(test)]
pub(crate) const MESSAGE_IDS: &[&str] = &[
    FACES_SECTION,
    SPECIMEN_SIDEBAR,
    SPECIMEN_TABS,
    SPECIMEN_TERMINAL,
    SPECIMEN_UI,
    SYSTEM_FONT,
    USE_ONE,
];

/// The terminal face's specimen: code, the same in every language.
const TERMINAL_SAMPLE: &str = "let answer = 42;\nif answer != 0 {\n    println!(\"ready\");\n}"; // i18n: data

/// What a control on the Fonts page asks the window to do.
#[derive(Clone, Debug)]
pub enum Report {
    /// Open the family picker for this face, or for every face at once.
    Family(Option<FontFace>),
    /// A size field was stepped or committed to this value.
    Size(NumberField, NumberChange),
    /// The field for this face's size was clicked at the size it shows: the
    /// window opens its text field there.
    TypeSize(NumberField, f32),
}

/// One face as the page draws it: the family it shows and the size it shows.
pub struct Face {
    /// The family, named for display.
    pub family: String,
    /// The size shown: a queued or saving edit wins over the file's.
    pub size: f32,
}

/// The values one render of the Fonts page draws.
pub struct Values {
    /// The face whose specimen the page titles.
    pub active: FontFace,
    /// Each face of [`FACES`], in that order.
    pub faces: [Face; 4],
}

/// What a control reports, as the page's controls share it.
type OnReport = dyn Fn(Report, &mut Window, &mut App);

/// The Fonts page: the family and size of every face, the button that gives
/// them one family, and the specimen of the face in use. `specimen` is the
/// window's live sample of that face, and `editing` the text field it holds a
/// size in while one is typed.
pub fn fonts(
    look: SettingsLook<'_>,
    values: Values,
    specimen: AnyElement,
    editing: impl Fn(NumberField) -> Option<Editing>,
    on_report: impl Fn(Report, &mut Window, &mut App) + 'static,
) -> Div {
    let on_report: Rc<OnReport> = Rc::new(on_report);
    let section = ui::section(look, &message(FACES_SECTION, &[]), None);
    let mut rows = div().flex().flex_col().min_w_0().child(section);
    for (index, (face, _)) in FACES.into_iter().enumerate() {
        let drawn = FaceRow {
            face,
            shown: &values.faces[index],
            look,
            editing: &editing,
            on_report: &on_report,
        };
        rows = rows.child(drawn.row());
    }
    rows.child(
        ui::row(look, &catalog::FONTS_ALL_ROW).control(all_families_button(look, &on_report)),
    )
    .child(ui::section(look, &specimen_title(values.active), None))
    .child(specimen)
}

/// One face's row, with everything its controls need to draw and report.
struct FaceRow<'a> {
    face: FontFace,
    shown: &'a Face,
    look: SettingsLook<'a>,
    editing: &'a dyn Fn(NumberField) -> Option<Editing>,
    on_report: &'a Rc<OnReport>,
}

impl FaceRow<'_> {
    /// The face's catalogued row: the button that opens its family, and the
    /// number for its size.
    fn row(&self) -> impl IntoElement {
        let look = self.look;
        let field = NumberField::FontSize(self.face);
        let id = field.selector();
        let size = self.shown.size;
        let on_report = self.on_report.clone();
        let row = ui::row(look, face_entry(self.face))
            .control(family_button(look, self.face, self.shown, self.on_report))
            .control(
                ui::number(
                    look,
                    Number {
                        id,
                        value: size,
                        range: FONT_SIZE_RANGE,
                        unit: Unit::Pixels,
                        look: Look::Steppers,
                        enabled: true,
                    },
                    (self.editing)(field),
                    move |change, window, cx| on_report(Report::Size(field, change), window, cx),
                    {
                        let on_report = self.on_report.clone();
                        move |window, cx| on_report(Report::TypeSize(field, size), window, cx)
                    },
                )
                .map(|number| {
                    #[cfg(all(feature = "integration-test", target_os = "macos"))]
                    let number = number.child(crate::native::native_probe(id));
                    number
                }),
            );
        #[cfg(all(feature = "integration-test", target_os = "macos"))]
        let row = div().child(row).child(crate::native::native_probe(format!(
            "fonts-{}",
            self.face.name()
        )));
        row
    }
}

/// The button that gives every face one family.
fn all_families_button(look: SettingsLook<'_>, on_report: &Rc<OnReport>) -> Stateful<Div> {
    let on_report = on_report.clone();
    font_button(look, "fonts-all", message(USE_ONE, &[]))
        .border_1()
        .border_color(rgb(look.active))
        .bg(rgb(look.surface))
        .on_click(move |_, window, cx| on_report(Report::Family(None), window, cx))
}

/// The face's family as a dropdown-styled button that opens the font picker.
fn family_button(
    look: SettingsLook<'_>,
    face: FontFace,
    shown: &Face,
    on_report: &Rc<OnReport>,
) -> Stateful<Div> {
    let on_report = on_report.clone();
    font_button(look, format!("fonts-{}-family", face.name()), "")
        .w(px(220.))
        .justify_between()
        .gap(px(6.))
        .border_1()
        .border_color(rgb(look.active))
        .bg(rgb(look.surface))
        .child(
            div()
                .min_w_0()
                .flex_1()
                .truncate()
                .child(family_label(&shown.family)),
        )
        .child(
            svg()
                .path("icons/chevron-down.svg")
                .size(px(12.))
                .flex_none()
                .text_color(rgb(look.muted)),
        )
        .on_click(move |_, window, cx| on_report(Report::Family(Some(face)), window, cx))
}

/// The compact button the page's family controls are drawn with, which the
/// font picker draws its rows with too.
pub fn font_button(
    look: SettingsLook<'_>,
    id: impl Into<SharedString>,
    label: impl Into<SharedString>,
) -> Stateful<Div> {
    let id = id.into();
    let selector = id.clone();
    div()
        .id(ElementId::Name(id.clone()))
        .debug_selector(move || selector.to_string())
        .row()
        .items_center()
        .justify_center()
        .h(px(28.))
        .px(px(8.))
        .min_w_0()
        .rounded(px(corners::CONTROL))
        .cursor_pointer()
        .hover(|style| style.bg(rgb(look.active)))
        .child(label.into())
        .map(|button| {
            #[cfg(all(feature = "integration-test", target_os = "macos"))]
            let button = button.child(crate::native::native_probe(id.to_string()));
            button
        })
}

/// How a family is shown: its name, which is data, except the platform's
/// interface font.
pub fn family_label(family: &str) -> String {
    // i18n: data
    if family == ".SystemUIFont" {
        message(SYSTEM_FONT, &[])
    } else {
        family.to_owned()
    }
}

/// The catalog entry of a face's row.
const fn face_entry(face: FontFace) -> &'static Entry {
    match face {
        FontFace::Terminal => &catalog::FONTS_TERMINAL,
        FontFace::Sidebar => &catalog::FONTS_SIDEBAR,
        FontFace::Tabs => &catalog::FONTS_TABS,
        FontFace::Ui => &catalog::FONTS_UI,
    }
}

/// The message titling the specimen of `face`.
fn specimen_title(face: FontFace) -> String {
    match face {
        FontFace::Terminal => message(SPECIMEN_TERMINAL, &[]),
        FontFace::Sidebar => message(SPECIMEN_SIDEBAR, &[]),
        FontFace::Tabs => message(SPECIMEN_TABS, &[]),
        FontFace::Ui => message(SPECIMEN_UI, &[]),
    }
}

/// The messages of the specimen's lines for a face. The terminal's is code,
/// which [`TERMINAL_SAMPLE`] holds instead.
fn sample_messages(face: FontFace) -> &'static [&'static str] {
    match face {
        FontFace::Terminal => &[],
        FontFace::Sidebar => &[
            "settings-fonts-sample-sidebar-1",
            "settings-fonts-sample-sidebar-2",
            "settings-fonts-sample-sidebar-3",
        ],
        FontFace::Tabs => &[
            "settings-fonts-sample-tabs-1",
            "settings-fonts-sample-tabs-2",
        ],
        FontFace::Ui => &["settings-fonts-sample-ui-1", "settings-fonts-sample-ui-2"],
    }
}

/// The face one render of the specimen draws, in the font it shows it in.
pub struct Specimen {
    /// The face whose sample lines it draws.
    pub face: FontFace,
    /// The configured face and size it draws them in.
    pub font: FontConfig,
}

/// The live sample of the face it is handed: its lines, and the characters
/// that tell two fonts apart, set in that face's own family and size.
pub fn specimen(look: SettingsLook<'_>, specimen: Specimen) -> Div {
    let Specimen { face, font } = specimen;
    let sample = match face {
        FontFace::Terminal => TERMINAL_SAMPLE.to_owned(),
        face => sample_messages(face)
            .iter()
            .map(|line| message(line, &[]))
            .collect::<Vec<_>>()
            .join("\n"),
    };
    let set = |text: &str| {
        div()
            .text_font(&font)
            .text_size(px(font.size))
            .line_height(px(font.line_height()))
            .child(text.to_owned())
    };
    div()
        .debug_selector(|| "settings-font-specimen".into())
        .map(|specimen_frame| {
            #[cfg(all(feature = "integration-test", target_os = "macos"))]
            let specimen_frame =
                specimen_frame.child(crate::native::native_probe("settings-font-specimen"));
            specimen_frame
        })
        .mt(px(12.))
        .flex()
        .flex_col()
        .min_w_0()
        .overflow_hidden()
        .gap(px(20.))
        .p(px(20.))
        .rounded(px(corners::CONTROL))
        .bg(rgb(look.surface))
        .child(ui::note(look, fl!("settings-fonts-size", size = font.size)))
        .child(set(&sample))
        .child(set("0O 1lI {} [] != <="))
}

#[cfg(test)]
mod tests;
