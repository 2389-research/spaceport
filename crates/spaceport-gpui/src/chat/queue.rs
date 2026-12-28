//! A chat's queued prompts as the window shows them: which prompt is open in
//! place, and the keyboard handles of each row and the Copy control under it.
//!
//! The prompt's own command id keys both, so a prompt that leaves the queue
//! passes neither its open state nor its handles to the next one. Nothing
//! here sends to the program: opening, folding and copying are local, and only
//! the row's removal sends.

use gpui::{App, FocusHandle, Window};
use spaceport_chat_protocol::CommandId;
use std::collections::{HashMap, HashSet, hash_map::Entry};

/// The keyboard handles of one queued prompt: its row, which opens and folds
/// it, and the Copy control under it.
pub(crate) struct QueueFocus {
    pub(crate) row: FocusHandle,
    pub(crate) copy: FocusHandle,
}

impl QueueFocus {
    fn new(cx: &App) -> Self {
        Self {
            row: cx.focus_handle().tab_stop(true),
            copy: cx.focus_handle().tab_stop(true),
        }
    }
}

/// The queued prompts the window shows open, and their keyboard handles.
#[derive(Default)]
pub(crate) struct Queue {
    open: HashSet<CommandId>,
    focus: HashMap<CommandId, QueueFocus>,
}

impl Queue {
    /// Whether the queued prompt `id` is open in place.
    pub(crate) fn is_open(&self, id: CommandId) -> bool {
        self.open.contains(&id)
    }

    /// Opens the queued prompt `id` in place or folds it again.
    pub(crate) fn toggle(&mut self, id: CommandId) {
        if !self.open.remove(&id) {
            self.open.insert(id);
        }
    }

    /// Forgets a prompt removed from the queue: it keeps neither its open
    /// state nor its keyboard handles.
    pub(crate) fn forget(&mut self, id: CommandId) {
        self.open.remove(&id);
        self.focus.remove(&id);
    }

    /// Drops the open state of prompts that no longer wait. Their handles go
    /// with [`Queue::sync`].
    pub(crate) fn retain(&mut self, waiting: impl Fn(CommandId) -> bool) {
        self.open.retain(|id| waiting(*id));
    }

    /// Gives every waiting prompt its keyboard handles and drops the handles
    /// of prompts that left, saying whether anything changed and whether a
    /// control that left held the keyboard.
    pub(crate) fn sync(&mut self, queued: &[CommandId], window: &Window, cx: &App) -> (bool, bool) {
        let stale: Vec<CommandId> = self
            .focus
            .keys()
            .filter(|id| !queued.contains(id))
            .copied()
            .collect();
        let lost = stale.iter().any(|id| {
            self.focus
                .get(id)
                .is_some_and(|focus| focus.row.is_focused(window) || focus.copy.is_focused(window))
        });
        let had_stale = !stale.is_empty();
        for id in &stale {
            self.focus.remove(id);
        }
        let mut created = false;
        for id in queued {
            if let Entry::Vacant(slot) = self.focus.entry(*id) {
                slot.insert(QueueFocus::new(cx));
                created = true;
            }
        }
        (had_stale || created, lost)
    }

    /// The handles of the prompt `id`, while it waits.
    pub(crate) fn focus(&self, id: CommandId) -> Option<&QueueFocus> {
        self.focus.get(&id)
    }

    /// Whether any row or Copy control holds the keyboard.
    pub(crate) fn focused(&self, window: &Window) -> bool {
        self.focus
            .values()
            .any(|focus| focus.row.is_focused(window) || focus.copy.is_focused(window))
    }

    /// Every handle through which a queue control can hold the keyboard.
    pub(crate) fn handles(&self) -> impl Iterator<Item = FocusHandle> + '_ {
        self.focus
            .values()
            .flat_map(|focus| [focus.row.clone(), focus.copy.clone()])
    }
}
