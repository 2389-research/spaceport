//! Pictures the agent points at, added to the transcript as it goes: the
//! files an agent message links as Markdown images follow that message
//! once it closes, and a finished tool call shows the images it wrote or
//! read. See [`crate::pictures`] for what counts as one.
//!
//! A message closes when the next entry starts. An agent that a background
//! task woke, with no prompt running, may end on a message nothing follows,
//! so that one also closes once it has been quiet for [`QUIET_MS`].

use spaceport_chat_protocol::{Author, Change, EntryId, EntryKind};

use super::{Session, Update, now_ms};

/// How long a message outside a prompt's turn goes without more text before
/// its pictures show. Text after that starts a message of its own.
pub(super) const QUIET_MS: u64 = 2_000;

/// What the session remembers so each message and tool call is looked at
/// once.
#[derive(Debug, Default)]
pub(super) struct Pictures {
    /// The agent message still open, whose links are read when it closes.
    open: Option<EntryId>,
    /// When the open message counts as closed, outside a prompt's turn.
    quiet: Option<u64>,
    /// Tool calls already looked at.
    tools: std::collections::HashSet<String>,
}

impl Pictures {
    /// When the open message counts as closed, if it is waiting to go quiet.
    pub(super) fn deadline(&self) -> Option<u64> {
        self.quiet
    }
}

impl<R: FnMut(Update)> Session<R> {
    /// Before `change` lands: when it starts an entry after an agent
    /// message, the pictures that message linked go between them, and the
    /// entry takes an id after theirs, as ids only grow.
    pub(super) fn pictures_before(&mut self, change: Change) -> Change {
        let Change::Push { mut entry } = change else {
            if let Change::Append { id, .. } = &change
                && self.pictures.open == Some(*id)
            {
                self.await_quiet();
            }
            return change;
        };
        if self.pictures.open == Some(entry.id) {
            return Change::Push { entry };
        }
        if self.show_linked() {
            entry.id = self.projector.renumber(entry.id);
        }
        if matches!(entry.kind, EntryKind::Agent { .. }) {
            self.pictures.open = Some(entry.id);
            self.await_quiet();
        }
        Change::Push { entry }
    }

    /// Outside a turn, gives the open message until [`QUIET_MS`] from now. In
    /// one, the entry that ends the turn closes it.
    fn await_quiet(&mut self) {
        self.pictures.quiet = self
            .phase
            .turn()
            .is_none()
            .then(|| now_ms().saturating_add(QUIET_MS));
    }

    /// Shows the pictures of a message that went quiet outside a turn.
    pub(super) fn poll_pictures(&mut self, now_ms: u64) {
        if self.pictures.quiet.is_none_or(|at| now_ms < at) {
            return;
        }
        self.pictures.quiet = None;
        if self.phase.turn().is_some() {
            return;
        }
        let open = self.pictures.open;
        if !self.show_linked() {
            // More text may still come to this message, with a picture.
            self.pictures.open = open;
        }
    }

    /// Closes the open message and adds the pictures it links after it.
    /// Whether it added any.
    fn show_linked(&mut self) -> bool {
        self.pictures.quiet = None;
        let Some(open) = self.pictures.open.take() else {
            return false;
        };
        let linked = self
            .transcript
            .entry(open)
            .and_then(|entry| match &entry.kind {
                EntryKind::Agent { text } => Some(crate::pictures::linked(text, &self.config.cwd)),
                _ => None,
            })
            .unwrap_or_default();
        let mut added = false;
        for image in linked.iter().filter_map(|path| crate::pictures::read(path)) {
            let picture = self.projector.image(Author::Agent, image);
            self.emit(picture);
            added = true;
        }
        added
    }

    /// After `change` landed: a tool call it finished shows the images it
    /// wrote or read.
    pub(super) fn pictures_after(&mut self, change: &Change) {
        let (Change::Push { entry } | Change::Replace { entry }) = change else {
            return;
        };
        let EntryKind::Tool(tool) = &entry.kind else {
            return;
        };
        if tool.status != spaceport_chat_protocol::ToolStatus::Completed
            || !self.pictures.tools.insert(tool.call_id.clone())
        {
            return;
        }
        let images = crate::pictures::of_tool(tool, &self.config.cwd);
        if images.is_empty() {
            return;
        }
        let mut entry = entry.clone();
        if let EntryKind::Tool(tool) = &mut entry.kind {
            tool.content.extend(images);
        }
        self.emit(Change::Replace { entry });
    }
}
