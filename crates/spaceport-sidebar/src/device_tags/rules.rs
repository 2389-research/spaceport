//! Local device tag records and normalization.
//! Saved JSON and input bounds belong to the desktop preference owner.

use serde::{Deserialize, Serialize};

/// Tags one device may carry.
pub const MAX_TAGS: usize = 8;
/// Characters one tag may keep, once its whitespace is collapsed.
pub const MAX_TAG_CHARS: usize = 24;

#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub(super) struct ComputerTags {
    pub(super) tags: Vec<String>,
    pub(super) updated_ms: u64,
}

impl ComputerTags {
    pub(super) fn new<T: AsRef<str>>(tags: impl IntoIterator<Item = T>, updated_ms: u64) -> Self {
        let mut kept: Vec<String> = Vec::new();
        for tag in tags {
            let Some(tag) = normalized(tag.as_ref()) else {
                continue;
            };
            if kept.len() < MAX_TAGS && !kept.iter().any(|other| same(other, &tag)) {
                kept.push(tag);
            }
        }
        Self {
            tags: kept,
            updated_ms,
        }
    }
}

pub fn normalized(text: &str) -> Option<String> {
    let tag: String = collapsed(text).chars().take(MAX_TAG_CHARS).collect();
    let tag = tag.trim_end();
    (!tag.is_empty()).then(|| tag.to_owned())
}

/// Whether `tags` are kept whole: no tag keeps more than [`MAX_TAG_CHARS`]
/// characters, and no more than [`MAX_TAGS`] tags remain once empty and
/// repeated ones are dropped. A command that takes tags from a user refuses
/// with this rather than let the store cut them.
pub fn within_limits<T: AsRef<str>>(tags: impl IntoIterator<Item = T>) -> bool {
    let mut kept: Vec<String> = Vec::new();
    for tag in tags {
        let tag = collapsed(tag.as_ref());
        if tag.chars().count() > MAX_TAG_CHARS {
            return false;
        }
        if !tag.is_empty() && !kept.iter().any(|other| same(other, &tag)) {
            if kept.len() == MAX_TAGS {
                return false;
            }
            kept.push(tag);
        }
    }
    true
}

/// `text` as a tag reads: its whitespace collapsed, and its words that hold a
/// control character dropped.
fn collapsed(text: &str) -> String {
    text.split_whitespace()
        .filter(|word| !word.chars().any(char::is_control))
        .collect::<Vec<_>>()
        .join(" ")
}

pub fn same(one: &str, other: &str) -> bool {
    one.to_lowercase() == other.to_lowercase()
}
