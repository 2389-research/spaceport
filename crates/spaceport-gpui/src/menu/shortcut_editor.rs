//! Editing GUI overrides from the shortcut reference. The field uses GPUI's
//! key notation, so aliases are editable without capturing desktop shortcuts.
//! The editor itself is `spaceport_menu::keybinds::editor::render`'s to draw.
// i18n: migrated
use super::Page;
use crate::i18n::fl;
use crate::{SpaceportWindow, config::Config, controls::CommandInfo, search_input::SearchInput};
use gpui::{Context, Div, Entity, KeyDownEvent, Window, prelude::*};
use spaceport_keymap::Keymap;
use spaceport_keymap::daemon::DaemonKeys;
use spaceport_menu::keybinds::editor::{Action, Hosts, Words, render};
use spaceport_settings::keys::Binding;

pub(super) struct Editor {
    info: &'static CommandInfo,
    input: Entity<SearchInput>,
    saving: bool,
    error: Option<String>,
}

#[derive(Clone, Copy)]
enum Edit {
    Save,
    Unbind,
    Reset,
}

impl SpaceportWindow {
    pub(super) fn edit_shortcut(
        &mut self,
        info: &'static CommandInfo,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self
            .menu
            .shortcut_editor
            .as_ref()
            .is_some_and(|editor| editor.saving)
        {
            return;
        }
        let keys = self
            .keymap()
            .bindings()
            .filter(|(command, _)| *command == info.command)
            .map(|(_, key)| key)
            .collect::<Vec<_>>()
            .join(" ");
        let input = cx.new(SearchInput::new);
        input.update(cx, |input, cx| {
            input.set_placeholder_with(
                || fl!("shortcut-editor-placeholder", example = "ctrl-shift-t"),
                cx,
            );
            input.set_appearance(self.config.ui.clone(), self.theme.clone(), cx);
            input.set_text_selected(&keys, cx);
            window.focus(&input.focus, cx);
        });
        self.menu.shortcut_editor = Some(Editor {
            info,
            input,
            saving: false,
            error: None,
        });
        self.menu.keybinds_scroll.set_offset(Default::default());
        cx.notify();
    }

    fn cancel_shortcut_edit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.menu.shortcut_editor = None;
        if let Some(search) = &self.menu.keybinds_search {
            window.focus(&search.read(cx).focus.clone(), cx);
        }
        cx.notify();
    }

    pub(super) fn shortcut_editor_key(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(editor) = self
            .menu
            .shortcut_editor
            .as_ref()
            .filter(|_| self.menu.page == Some(Page::Keybinds))
        else {
            return false;
        };
        let input = editor.input.read(cx);
        if !input.focus.is_focused(window) {
            return false;
        }
        if input.is_composing() {
            return true;
        }
        match event.keystroke.key.as_str() {
            "escape" => self.cancel_shortcut_edit(window, cx),
            "enter" => self.save_shortcut_edit(Edit::Save, window, cx),
            _ => return true, // The field owns typing and native text editing.
        }
        cx.stop_propagation();
        window.prevent_default();
        true
    }

    fn save_shortcut_edit(&mut self, edit: Edit, window: &mut Window, cx: &mut Context<Self>) {
        self.save_shortcut_with(
            edit,
            |name, binding| Config::save_keybinding(name, binding, crate::config::check_keymap),
            window,
            cx,
        );
    }

    fn save_shortcut_with(
        &mut self,
        edit: Edit,
        save: impl FnOnce(&'static str, Option<Binding>) -> crate::Result<()> + Send + 'static,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // What the command inherits is read before the editor is borrowed
        // mutably: a save is written against it, not against the whole list.
        let inherited = self
            .menu
            .shortcut_editor
            .as_ref()
            .filter(|editor| !editor.saving)
            .map(|editor| (editor.info, self.keys_inherited(editor.info)));
        let Some((info, inherited)) = inherited else {
            return;
        };
        let Some(editor) = self.menu.shortcut_editor.as_mut() else {
            return;
        };
        if editor.input.read(cx).is_composing() {
            return;
        }
        let keys: Vec<String> = editor
            .input
            .read(cx)
            .text()
            .split_whitespace()
            .take(9) // The keymap rejects more than eight aliases.
            .map(str::to_owned)
            .collect();
        let name = info.name;
        let binding = match edit {
            // Reset drops the entry; Unbind writes the empty list that binds
            // nothing; Save writes only what it changed.
            Edit::Reset => None,
            Edit::Unbind => Some(Binding::Many(Vec::new())),
            Edit::Save => changed_binding(&inherited, &keys),
        };
        let mut overrides = self.config.keybinding_overrides.clone();
        if let Some(binding) = &binding {
            overrides.insert(name.into(), binding.clone());
        } else {
            overrides.remove(name);
        }
        if let Err(error) =
            Keymap::with_overrides(&overrides, &self.config.pane_keys, &DaemonKeys::default())
        {
            editor.error = Some(error.to_string());
            cx.notify();
            return;
        }
        editor.error = None;
        editor.saving = true;
        let input = editor.input.clone();
        let saved = cx
            .background_executor()
            .spawn(async move { save(name, binding) });
        cx.spawn_in(window, async move |this, cx| {
            let result = saved.await;
            let _ = this.update_in(cx, |this, window, cx| {
                let current = this
                    .menu
                    .shortcut_editor
                    .as_ref()
                    .is_some_and(|editor| editor.input == input);
                match result {
                    Ok(()) => {
                        if current {
                            this.cancel_shortcut_edit(window, cx);
                        }
                        this.load_gui_config(cx);
                    }
                    Err(error) => {
                        if current && let Some(editor) = &mut this.menu.shortcut_editor {
                            editor.saving = false;
                            editor.error = Some(error.to_string());
                        } else {
                            this.notices.show(
                                crate::notice::Cause::Configuration,
                                fl!("shortcut-editor-save-failed", error = error.to_string()),
                            );
                        }
                    }
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    /// The keys the command has without an entry of its own: the catalog's and
    /// Herdr's, which a saved change is written against.
    fn keys_inherited(&self, info: &CommandInfo) -> Vec<String> {
        crate::config::keymap_without(&self.config, info.name)
            .unwrap_or_default()
            .bindings()
            .filter(|(command, _)| *command == info.command)
            .map(|(_, key)| key.to_owned())
            .collect()
    }

    /// The keys Herdr's own `[keys]` still sets for the command, which a later
    /// change there keeps reaching.
    fn keys_from_herdr(&self, info: &CommandInfo) -> Vec<String> {
        crate::config::keymap_without(&self.config, info.name)
            .unwrap_or_default()
            .inherited(info.command)
            .map(str::to_owned)
            .collect()
    }

    pub(super) fn render_shortcut_editor(&self, cx: &mut Context<Self>) -> Option<Div> {
        let editor = self.menu.shortcut_editor.as_ref()?;
        let words = self.editor_words(editor);
        Some(render::panel(
            &self.theme,
            super::danger(&self.theme),
            Hosts {
                error: editor.error.as_deref(),
                saving: editor.saving,
                words: &words,
            },
            editor.input.clone().into_any_element(),
            |action, button| match action {
                Action::Cancel => button.on_click(
                    cx.listener(|this, _, window, cx| this.cancel_shortcut_edit(window, cx)),
                ),
                Action::Reset => button.on_click(cx.listener(|this, _, window, cx| {
                    this.save_shortcut_edit(Edit::Reset, window, cx)
                })),
                Action::Save => button.on_click(cx.listener(|this, _, window, cx| {
                    this.save_shortcut_edit(Edit::Save, window, cx)
                })),
                Action::Unbind => button.on_click(cx.listener(|this, _, window, cx| {
                    this.save_shortcut_edit(Edit::Unbind, window, cx)
                })),
            },
        ))
    }
}

impl SpaceportWindow {
    /// The editor's words, naming the command whose shortcut it edits and the
    /// keys Herdr still sets for it.
    fn editor_words(&self, editor: &Editor) -> Words {
        let inherited = self.keys_from_herdr(editor.info);
        Words {
            cancel: fl!("shortcut-editor-cancel"),
            hint: fl!("shortcut-editor-hint"),
            inherited: if inherited.is_empty() {
                String::new()
            } else {
                fl!("shortcut-editor-inherited", keys = inherited.join(" "))
            },
            note: fl!("shortcut-editor-note"),
            reset: fl!("shortcut-editor-reset"),
            save: fl!("shortcut-editor-save"),
            saving: fl!("shortcut-editor-saving"),
            title: fl!(
                "shortcut-editor-title",
                command = crate::i18n::command(editor.info)
            ),
            unbind: fl!("shortcut-editor-unbind"),
        }
    }
}

/// What saving `keys` over `inherited` writes: only the keys the user added and
/// removed, so a later Herdr `[keys]` change still reaches the command. `None`
/// when nothing changed, which drops the command's entry; an empty draft is the
/// empty list, which unbinds the command as it always has.
fn changed_binding(inherited: &[String], keys: &[String]) -> Option<Binding> {
    if keys.is_empty() {
        return (!inherited.is_empty()).then(|| Binding::Many(Vec::new()));
    }
    let added: Vec<String> = keys
        .iter()
        .filter(|key| !inherited.iter().any(|held| same_key(held, key)))
        .cloned()
        .collect();
    let removed: Vec<String> = inherited
        .iter()
        .filter(|held| !keys.iter().any(|key| same_key(held, key)))
        .cloned()
        .collect();
    (!added.is_empty() || !removed.is_empty()).then_some(Binding::Delta {
        add: added,
        remove: removed,
    })
}

/// Whether two keystrokes name the same key, whichever way each is written.
fn same_key(left: &str, right: &str) -> bool {
    let canonical = |key: &str| {
        spaceport_keymap::parse_keystroke(key)
            .map(|key| key.unparse(spaceport_keymap::HOST_OS))
            .unwrap_or_else(|_| key.trim().to_owned())
    };
    canonical(left) == canonical(right)
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests;

#[cfg(all(feature = "integration-test", target_os = "linux"))]
mod native;
#[cfg(all(feature = "integration-test", target_os = "linux"))]
pub(crate) use native::verify as verify_native;
