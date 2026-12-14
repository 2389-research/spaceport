//! The page's rhythm, after iA Writer: prose keeps a book's line length,
//! headings stay near the text's size and bind to what follows them, and
//! the space between blocks says how they relate. Sizes are in ems of the
//! chat's text, so the rhythm holds at every zoom.

use crate::chat::rich::{Block, Kind};
use pulldown_cmark::HeadingLevel;

/// Widest a line of prose runs at the default reading width, in ems: about
/// 65 to 70 characters, where reading is easiest. Code, tables, and
/// pictures take the whole column.
pub(super) const MEASURE: f32 = 34.;

/// A line of prose, as a multiple of its size. Every reading surface sets
/// its text this way, so a plain fallback line reads like prepared prose.
pub(in crate::chat::view) const LINE_HEIGHT: f32 = 1.6;

/// A heading's lines, tighter than prose so the heading reads as one line
/// however it wraps.
pub(super) const HEADING_LINE_HEIGHT: f32 = 1.3;

/// Space between a list's marker and its text, in ems.
pub(super) const MARKER_GAP: f32 = 0.55;

/// One level of a nested list's indent, in ems.
pub(super) const INDENT: f32 = 1.5;

/// How far a quote's text sits past its rule, in ems.
pub(super) const QUOTE_INSET: f32 = 0.7;

/// Air around a rule, in ems: a rule separates, so it takes room on both
/// sides rather than reading as part of either block.
const RULE_SPACE: f32 = 1.;

/// Space above `block` when `previous` comes before it, in ems of the
/// chat's text.
pub(super) fn space_before(previous: Option<&Block>, block: &Block) -> f32 {
    let Some(previous) = previous else {
        return 0.;
    };
    match (kind(previous), kind(block)) {
        // A heading belongs to what follows, so it keeps its distance from
        // what came before and stays close to its own text. Its air is
        // measured in its own size, which is larger than the text's.
        (_, Some(Kind::Heading(level))) => heading_space(level),
        (Some(Kind::Heading(_)), _) => 0.35,
        // A rule takes the same room above and below, so it reads as a
        // divider between what it separates.
        (_, Some(Kind::Rule)) | (Some(Kind::Rule), _) => RULE_SPACE,
        // Items of one list read as one block.
        (Some(item), Some(next)) if is_item(item) && is_item(next) => 0.3,
        _ => 0.75,
    }
}

/// The room above a heading of `level`, in ems of the chat's text: its air
/// in its own size, so a larger heading is given more of it.
fn heading_space(level: HeadingLevel) -> f32 {
    let air = match level {
        HeadingLevel::H1 | HeadingLevel::H2 => 1.4,
        _ => 1.1,
    };
    air * heading_scale(level)
}

/// How much larger than the text a heading is set. Deeper levels are set
/// at the text's size; their weight sets them apart.
pub(super) fn heading_scale(level: HeadingLevel) -> f32 {
    match level {
        HeadingLevel::H1 => 1.35,
        HeadingLevel::H2 => 1.18,
        HeadingLevel::H3 => 1.05,
        _ => 1.,
    }
}

/// Whether `block` is prose, which keeps to [`MEASURE`].
pub(super) fn is_prose(block: &Block) -> bool {
    kind(block).is_some_and(|kind| kind != Kind::Rule)
}

fn kind(block: &Block) -> Option<Kind> {
    match block {
        Block::Paragraph { kind, .. } => Some(*kind),
        _ => None,
    }
}

fn is_item(kind: Kind) -> bool {
    matches!(kind, Kind::Bullet | Kind::Numbered(_))
}

#[cfg(test)]
mod tests;
