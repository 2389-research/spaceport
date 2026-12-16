//! What helps the user write a prompt, the same in every client: completing
//! the agent's slash commands, recalling earlier prompts, and stepping the
//! session's settings (model, thinking level, mode).

use crate::{
    ATTACHED, Command, CommandId, ConfigOption, EntryId, EntryKind, OptionCategory, OptionKind,
    OptionValue, SlashCommand, Transcript,
};

/// Commands offered for completion at most.
pub const COMPLETIONS: usize = 6;
/// Prompts remembered for recall.
const HISTORY: usize = 100;

/// The agent's commands that complete `text`, a `/` and part of a name with
/// nothing after it yet.
pub fn completions<'a>(transcript: &'a Transcript, text: &str) -> Vec<&'a SlashCommand> {
    let Some(typed) = text.strip_prefix('/') else {
        return Vec::new();
    };
    if typed.contains(char::is_whitespace) {
        return Vec::new();
    }
    transcript
        .commands
        .iter()
        .filter(|command| command.name.starts_with(typed) && command.name != typed)
        .take(COMPLETIONS)
        .collect()
}

/// One prompt Up and Down step through.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Prompt {
    /// The exact submit it came back as, when this view made it: a prompt it
    /// sent, or one a previous launch kept. Two prompts with the same words
    /// stay apart by this, so each is recalled with its own files. A prompt
    /// only the transcript shows names none, and so is given no files.
    pub id: Option<CommandId>,
    /// Its words, as the person typed them.
    pub text: String,
}

impl Prompt {
    /// A prompt the transcript shows, which this view holds no payload for.
    fn shown(text: &str) -> Self {
        Self {
            id: None,
            text: text.to_owned(),
        }
    }

    /// A prompt this view sent, as the exact submit `id` it went out as when
    /// the view holds payloads for what it sends.
    fn own(text: &str, id: Option<CommandId>) -> Self {
        Self {
            id,
            text: text.to_owned(),
        }
    }

    /// Whether Up and Down step onto it. A prompt only the transcript shows
    /// needs words; one this view made is recalled even when its words were
    /// all in the files it carried.
    fn recallable(&self) -> bool {
        self.id.is_some() || !self.text.trim().is_empty()
    }
}

/// Recalling earlier prompts: the session's own, sent from any client or
/// replayed from its history, then those a previous launch could not deliver,
/// then those still queued, newest last.
#[derive(Default)]
pub struct History {
    /// The prompts being stepped through, taken when recall starts so the
    /// transcript growing meanwhile does not shift them.
    prompts: Vec<Prompt>,
    /// The index being shown, while the user steps through.
    at: Option<usize>,
    /// Prompts a previous launch could not confirm, oldest first. Matching
    /// transcript text cannot identify the submission or its files.
    restored: Vec<Prompt>,
    /// The prompt this view sent last, until the transcript shows it, so it
    /// recalls before the program echoes it, or when it refused it.
    sent: Option<Sent>,
}

/// A prompt this view sent, and what the session already held then: only
/// an entry or queued prompt newer than those can be its echo, not an
/// earlier prompt with its text. Ids stay put when the transcript trims.
struct Sent {
    /// The exact submit it went out as, when the view holds payloads.
    id: Option<CommandId>,
    prompt: String,
    after: Option<EntryId>,
    queued: Vec<CommandId>,
}

impl Sent {
    fn shown(&self, transcript: &Transcript) -> bool {
        let entries = transcript
            .entries
            .iter()
            .filter(|entry| self.after.is_none_or(|after| entry.id > after))
            .filter_map(|entry| typed_entry(&entry.kind));
        let queued = transcript
            .queued
            .iter()
            .filter(|queued| !self.queued.contains(&queued.id))
            .map(|queued| queued.text.as_str());
        entries.chain(queued).any(|prompt| prompt == self.prompt)
    }
}

impl History {
    /// Notes a prompt this view sent to the session `transcript` mirrors, as
    /// the exact submit `id` it went out as, and ends recall. A view that
    /// holds no payload for what it sends names none.
    pub fn push(&mut self, prompt: &str, id: Option<CommandId>, transcript: &Transcript) {
        self.at = None;
        self.sent = Some(Sent {
            id,
            prompt: prompt.to_owned(),
            after: transcript.last_entry_id(),
            queued: transcript.queued.iter().map(|queued| queued.id).collect(),
        });
    }

    pub fn recalling(&self) -> bool {
        self.at.is_some()
    }

    /// Notes a prompt a previous launch could not deliver, as the exact
    /// submit `id` it comes back as, so Up recalls it though no transcript
    /// shows it, with the files that went out with its own words. Nothing
    /// here is sent again.
    pub fn restore(&mut self, prompt: &str, id: CommandId) {
        // A restored prompt is this view's own, so it is recalled even when
        // its words were all in the files it carried.
        self.restored.push(Prompt::own(prompt, Some(id)));
    }

    /// Drops only the restored submission whose payload the view took back.
    pub fn discard_restored(&mut self, id: CommandId) {
        self.restored.retain(|prompt| prompt.id != Some(id));
    }

    pub fn stop(&mut self) {
        self.at = None;
    }

    /// The prompt before the one shown, or the newest.
    pub fn older(&mut self, transcript: &Transcript) -> Option<Prompt> {
        let at = match self.at {
            Some(0) => 0,
            Some(at) => at - 1,
            None => {
                self.collect(transcript);
                self.prompts.len().checked_sub(1)?
            }
        };
        self.at = Some(at);
        self.prompts.get(at).cloned()
    }

    /// The prompt after the one shown, or a prompt of no words and no submit
    /// past the newest, which leaves the browse.
    pub fn newer(&mut self) -> Option<Prompt> {
        let at = self.at? + 1;
        if at >= self.prompts.len() {
            self.at = None;
            return Some(Prompt::default());
        }
        self.at = Some(at);
        self.prompts.get(at).cloned()
    }

    fn collect(&mut self, transcript: &Transcript) {
        if self
            .sent
            .as_ref()
            .is_some_and(|sent| sent.shown(transcript))
        {
            self.sent = None;
        }
        let mut recalled: Vec<Prompt> = Vec::new();
        let sent = self
            .sent
            .as_ref()
            .map(|sent| Prompt::own(&sent.prompt, sent.id));
        for prompt in prompts(transcript)
            .map(Prompt::shown)
            .chain(self.restored.iter().cloned())
            .chain(sent)
        {
            if !prompt.recallable() {
                continue;
            }
            // Only a prompt the transcript shows is dropped as a repeat: one
            // this view made stands for a submit of its own, with its own
            // files, whatever words another prompt carried.
            let repeat =
                prompt.id.is_none() && recalled.last().is_some_and(|last| last.text == prompt.text);
            if repeat {
                continue;
            }
            recalled.push(prompt);
        }
        let skip = recalled.len().saturating_sub(HISTORY);
        recalled.drain(..skip);
        self.prompts = recalled;
    }
}

/// Every prompt in the session, as the user typed it, oldest first: those
/// the transcript shows, then those still queued.
fn prompts(transcript: &Transcript) -> impl Iterator<Item = &str> {
    let shown = transcript
        .entries
        .iter()
        .filter_map(|entry| typed_entry(&entry.kind));
    shown.chain(transcript.queued.iter().map(|queued| queued.text.as_str()))
}

fn typed_entry(kind: &EntryKind) -> Option<&str> {
    match kind {
        EntryKind::User { text, files } => Some(typed(text, *files)),
        _ => None,
    }
}

/// A prompt's text without the `files` lines the transcript added after it,
/// one per file it carried. `files` comes from the peer, so the work is
/// bounded by the text: it stops at the first line that names no file.
pub fn typed(shown: &str, files: usize) -> &str {
    let mut text = shown;
    for _ in 0..files {
        match text.rsplit_once('\n') {
            Some((before, line)) if line.starts_with(ATTACHED) => text = before,
            None if text.starts_with(ATTACHED) => return "",
            _ => break,
        }
    }
    text
}

/// The command that moves `option` one choice along (`step` of 1 or -1),
/// or flips it when it is a toggle.
pub fn step(option: &ConfigOption, step: isize) -> Option<Command> {
    let value = match &option.kind {
        OptionKind::Select { choices, current } => {
            if choices.len() < 2 {
                return None;
            }
            let at = choices.iter().position(|choice| &choice.id == current);
            let len = choices.len() as isize;
            let next = at.map_or(0, |at| (at as isize + step).rem_euclid(len)) as usize;
            OptionValue::Choice {
                id: choices.get(next)?.id.clone(),
            }
        }
        OptionKind::Toggle { current } => OptionValue::Toggle { value: !current },
    };
    Some(Command::SetOption {
        id: option.id.clone(),
        value,
    })
}

/// The next session mode: the agent's mode setting when it has one, else
/// its older list of modes.
pub fn next_mode(transcript: &Transcript) -> Option<Command> {
    if let Some(option) = transcript.option(OptionCategory::Mode) {
        return step(option, 1);
    }
    let modes = transcript.modes.as_ref()?;
    let index = modes
        .available
        .iter()
        .position(|mode| mode.id == modes.current)
        .map_or(0, |index| (index + 1) % modes.available.len());
    let mode = modes.available.get(index)?;
    Some(Command::SetMode {
        id: mode.id.clone(),
    })
}
