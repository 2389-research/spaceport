// ABOUTME: Draw a shared SSH host form for the enabled runtimes.
// ABOUTME: Return runtime choice and submission to the window.
//! The Add Device form: the machine to reach, the name it takes in the
//! catalog, and the Herdr session it opens, with what the request that was
//! submitted is doing.

use crate::devices::{Field, Submit, button, field, form, form_body, form_footer};
use gpui::prelude::*;
use gpui::*;
use spaceport_settings::Theme;

/// A host is added to exactly one runtime.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Runtime {
    Core,
    Rex,
}

/// The form, as the app prepared it.
pub struct Form {
    /// Selected runtime and button labels when both are enabled.
    pub runtimes: Option<(Runtime, String, String)>,
    /// The sentence above the fields.
    pub intro: String,
    /// The values the form asks for, top to bottom.
    pub fields: Vec<Field>,
    /// Why the last add failed, in the dialog's words.
    pub error: Option<String>,
    /// What the submitted request is doing, if one was sent.
    pub status: Option<String>,
    /// The footer's button.
    pub submit: Submit,
    /// The colour a failure is written in, which the app takes from the
    /// theme's contrast rules.
    pub danger: Rgba,
}

/// What pressing the form's button asks the window to do.
pub enum Action {
    Select(Runtime),
    /// Add the machine the fields name.
    Submit,
}

/// The form under the dialog's frame. `interact` takes the painted button back
/// and wires what pressing it does.
pub fn body(
    theme: &Theme,
    values: Form,
    mut interact: impl FnMut(Action, Stateful<Div>) -> Stateful<Div>,
) -> Div {
    let Form {
        runtimes,
        intro,
        fields,
        error,
        status,
        submit,
        danger,
    } = values;
    let mut body = form_body("device-setup-body");
    if let Some((current, core, rex)) = runtimes {
        let mut row = div().flex().flex_none().gap(px(4.));
        for (runtime, label, id) in [
            (Runtime::Core, core, "device-setup-core"),
            (Runtime::Rex, rex, "device-setup-rex"),
        ] {
            let choice = button(
                theme,
                &Submit {
                    selector: id.into(),
                    label: label.clone(),
                    enabled: true,
                },
            )
            .role(Role::Button)
            .aria_label(label)
            .when(runtime == current, |b| {
                b.bg(rgb(theme.primary()))
                    .text_color(rgb(theme.text_on(theme.primary())))
            });
            row = row.child(interact(Action::Select(runtime), choice));
        }
        body = body.child(row);
    }
    body = body.child(
        div()
            .flex_none()
            .text_color(rgb(theme.subtext()))
            .child(intro),
    );
    for value in fields {
        body = body.child(field(value));
    }
    if let Some(error) = error {
        body = body.child(div().flex_none().text_color(danger).child(error));
    }
    if let Some(status) = status {
        body = body.child(
            div()
                .debug_selector(|| "device-setup-status".into())
                .flex_none()
                .text_color(rgb(theme.muted))
                .child(status),
        );
    }
    let footer = form_footer(theme, Some("device-setup-footer"))
        .child(interact(Action::Submit, button(theme, &submit)));
    form(body, footer)
}
