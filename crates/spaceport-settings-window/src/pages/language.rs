//! General > Language: the `language` setting, offered as System and every
//! language with messages, each named in itself so a reader finds their own
//! whatever the windows show.
//!
//! The page builds and words the picker's list; the window keeps which list is
//! open, the focus it hands back, and the save a pick stands for.

use crate::look::SettingsLook;
use crate::ui;
use gpui::*;
use spaceport_i18n::{FluentValue, Language, LanguageIdentifier, Locale, message};
use spaceport_settings::catalog;
use spaceport_settings::fields::DropdownField;
use std::rc::Rc;

/// The one dropdown this page draws.
const FIELD: DropdownField = DropdownField::Language;
/// The choice that follows the system's languages.
const SYSTEM: &str = "settings-general-language-system";
/// The choice for a configured tag that has no messages here.
const UNAVAILABLE: &str = "settings-general-language-unavailable";

/// Every id this module names, so a test can check each is a message.
#[cfg(test)]
pub(crate) const MESSAGE_IDS: &[&str] = &[SYSTEM, UNAVAILABLE];

/// The picker's choices in order: the system's languages, each language
/// with messages, and the configured tag when it has none, so the setting
/// shows as it is rather than as a choice it is not.
pub fn language_choices(configured: &Language) -> Vec<Language> {
    let mut choices: Vec<_> = std::iter::once(Language::System)
        .chain(
            spaceport_i18n::available()
                .into_iter()
                .map(Language::Locale),
        )
        .collect();
    if !choices.contains(configured) {
        choices.push(configured.clone());
    }
    choices
}

/// A choice as the picker names it: a language by its endonym, System and
/// a tag without messages by what they show, and a pseudo-locale by its tag.
fn label(language: &Language, available: &[Locale], system: &[LanguageIdentifier]) -> String {
    let shown = |language: &Language| spaceport_i18n::endonym(&language.resolve(available, system));
    match language {
        Language::System => message(SYSTEM, &[("language", FluentValue::from(shown(language)))]),
        Language::Locale(locale) if available.contains(locale) => spaceport_i18n::endonym(locale),
        Language::Locale(locale) if locale.pseudo().is_some() => locale.to_string(),
        Language::Locale(locale) => message(
            UNAVAILABLE,
            &[
                ("tag", FluentValue::from(locale.to_string())),
                ("language", FluentValue::from(shown(language))),
            ],
        ),
    }
}

/// The Language row: the setting as it stands, and every choice beneath it
/// while the window has the list open. The page reports the list it would
/// open, the index a pick stands for and the dismissal; the window answers
/// each with the list it holds and the language it saves.
pub fn language<'a>(
    look: SettingsLook<'a>,
    configured: &Language,
    enabled: bool,
    open: Option<&ui::Dropdown>,
    on_open: impl Fn(Vec<SharedString>, usize, &mut Window, &mut App) + 'static,
    on_pick: impl Fn(usize, &mut Window, &mut App) + 'static,
    on_dismiss: impl Fn(&mut Window, &mut App) + 'static,
) -> ui::Row<'a> {
    let available = spaceport_i18n::available();
    let system = spaceport_i18n::system_languages();
    let choices = language_choices(configured);
    let selected = choices
        .iter()
        .position(|choice| choice == configured)
        .unwrap_or(0);
    let options: Vec<SharedString> = choices
        .iter()
        .map(|choice| SharedString::from(label(choice, &available, &system)))
        .collect();
    let current = options.get(selected).cloned().unwrap_or_default();
    let options = Rc::new(options);
    ui::row(look, &catalog::GENERAL_LANGUAGE).control(ui::dropdown(
        look,
        FIELD.selector(),
        current,
        false,
        enabled,
        open.filter(|open| open.field == FIELD),
        move |window, cx| on_open(options.as_ref().clone(), selected, window, cx),
        on_pick,
        on_dismiss,
    ))
}

#[cfg(test)]
mod tests;
