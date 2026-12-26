// ABOUTME: Finds explicit links whose visible text names a different site than they open.
// ABOUTME: Terminal panes and chat messages share the one rule that asks first.
//! A web link whose visible text promises something its address does not
//! keep. Terminal panes and chat messages both read a link's text through
//! this module, so one set of rules decides when opening it asks first.
//!
//! A link's text names a site when its first word is one, a bare site name
//! with or without a path; the words after it only say more about that site.
//! A site named later is prose and not a promise, since `sign in with
//! github.com` may honestly open the page that runs that sign-in.

mod reading;

use crate::browser::WebUrl;
use spaceport_client::text::safe_text;

/// The most characters of a link's text the question shows.
pub(crate) const MAX_SHOWN_TEXT: usize = 200;

/// One row of a link's text.
pub(crate) struct Row {
    /// The text on that row, as shown.
    text: String,
    /// Whether the text reaches the last column, where a terminal wraps.
    full: bool,
}

impl Row {
    pub(crate) fn new(text: String, full: bool) -> Self {
        Self { text, full }
    }
}

/// A web link whose text promises something its address does not keep.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct DisguisedLink {
    pub(crate) url: WebUrl,
    /// The text on screen, safe to show and bounded.
    pub(crate) text: String,
    pub(crate) broken: Promise,
}

/// What the text of a link promises.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Promise {
    /// An `https` address, where the link opens the same site over `http`.
    Secure,
    /// A site, where the link opens another one.
    Site,
}

impl DisguisedLink {
    /// The link `text` describes to `url`, when the text breaks a promise.
    /// A chat message shows its link label as one run of text, styled or not.
    pub(crate) fn from_text(text: &str, url: &WebUrl) -> Option<Self> {
        Self::from_rows(&[Row::new(text.to_owned(), false)], url)
    }

    /// The link `rows` describe to `url`, when the text breaks a promise.
    pub(crate) fn from_rows(rows: &[Row], url: &WebUrl) -> Option<Self> {
        let broken = reading::broken_promise(rows, url)?;
        Some(Self {
            url: url.clone(),
            text: safe_text(&reading::shown(rows), MAX_SHOWN_TEXT)
                .trim()
                .to_owned(),
            broken,
        })
    }
}

/// The promise the text of a link to `url` breaks, if any.
#[cfg(test)]
pub(crate) fn broken_promise(text: &str, url: &WebUrl) -> Option<Promise> {
    reading::broken_promise(&[Row::new(text.to_owned(), false)], url)
}
