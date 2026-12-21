//! The failures this crate returns, as the person using the app reads them
//! (docs/i18n.md): beside the `Error` it words. Every enum keeps its English
//! `Display` for logs, and the one sentence whose words differ from the log
//! line is written out from `error-palette.ftl`.
// i18n: migrated

mod settings;

#[cfg(test)]
mod tests;
