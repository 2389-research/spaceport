//! What the page's reports do to the settings file: a preview and a dismissal
//! write nothing, a confirm writes the changed keys once, a restart reads them
//! back, unrelated preferences survive, and a refused write keeps the page
//! offering a retry (PRD PF-02, T08).
#![allow(clippy::unwrap_used)]
use super::super::*;
use core::prelude::v1::test;
use spaceport_settings::Config;
use spaceport_settings::session_identity_draft::SessionIdentityDraft;
use std::error::Error;
use std::path::{Path, PathBuf};

/// A profile with the identity on at treatment 12, preferences around it, and
/// a key this build does not know, as a person's file can hold.
const PROFILE: &str = "\
theme = \"Nord\"
# Kept by hand.
[sidebar]
indent = 20
[session_identity]
enabled = true
treatment = 12
future_key = \"keep\"
";

/// A directory of one test's own, removed when it drops.
struct Scratch(PathBuf);

impl Scratch {
    fn new(name: &str) -> std::io::Result<Self> {
        let path = std::env::temp_dir().join(format!(
            "spaceport-settings-window-{name}-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&path);
        std::fs::create_dir_all(&path)?;
        Ok(Self(path))
    }

    fn file(&self) -> PathBuf {
        self.0.join("config.local.toml")
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// A profile file, which lives as long as the [`Scratch`] beside it.
fn profile(name: &str) -> Result<(Scratch, PathBuf), Box<dyn Error>> {
    let scratch = Scratch::new(name)?;
    let path = scratch.file();
    std::fs::write(&path, PROFILE)?;
    Ok((scratch, path))
}

/// The draft the window holds for [`PROFILE`].
fn draft() -> Result<SessionIdentityDraft, Box<dyn Error>> {
    Ok(SessionIdentityDraft::of(
        Config::parse(PROFILE)?.session_identity,
    ))
}

/// What the window does with a report: preview it, confirm it, or retry the
/// refused write.
fn apply(draft: &mut SessionIdentityDraft, path: &Path, report: Report) {
    match report {
        Report::Preview(change) => {
            draft.preview(change);
        }
        Report::Confirm => {
            draft.confirm(path).ok();
        }
        Report::Retry => {
            draft.retry(path).ok();
        }
        Report::EditTint => {}
    }
}

fn treatment(id: u8) -> Treatment {
    Treatment::new(id).unwrap()
}

/// Hovering and arrowing through the treatments, then dismissing the page,
/// leaves the file exactly as it was.
#[test]
fn a_preview_and_a_dismissal_write_nothing() -> Result<(), Box<dyn Error>> {
    let (_scratch, path) = profile("preview")?;
    let mut draft = draft()?;
    let committed = draft.committed();
    for report in [
        Report::Preview(SessionIdentityChange::Treatment(treatment(40))),
        Report::Preview(SessionIdentityChange::Show(false)),
        Report::Preview(SessionIdentityChange::ColorMode(ColorMode::Tinted)),
    ] {
        apply(&mut draft, &path, report);
    }
    assert!(draft.previewing());
    assert_eq!(
        std::fs::read_to_string(&path)?,
        PROFILE,
        "a preview writes nothing"
    );

    // Escape, focus loss or closing the page.
    draft.revert();
    assert_eq!(draft.shown(), committed);
    assert_eq!(std::fs::read_to_string(&path)?, PROFILE);
    Ok(())
}

/// A confirm writes the keys that changed, once, and a restart reads them back.
#[test]
fn a_confirm_writes_the_changed_keys_once_and_a_restart_reads_them() -> Result<(), Box<dyn Error>> {
    let (_scratch, path) = profile("confirm")?;
    let mut draft = draft()?;
    apply(
        &mut draft,
        &path,
        Report::Preview(SessionIdentityChange::StartingSize(StartingSize::Tab)),
    );
    apply(
        &mut draft,
        &path,
        Report::Preview(SessionIdentityChange::Motion(Motion::Still)),
    );
    apply(&mut draft, &path, Report::Confirm);

    let text = std::fs::read_to_string(&path)?;
    let confirmed = Config::parse(&text)?.session_identity;
    assert_eq!(confirmed.starting_size, StartingSize::Tab);
    assert_eq!(confirmed.motion, Motion::Still);
    assert_eq!(
        confirmed.treatment.id(),
        12,
        "an unchanged key is untouched"
    );
    assert!(!draft.previewing());

    // A second confirm has nothing left to write.
    apply(&mut draft, &path, Report::Confirm);
    assert_eq!(std::fs::read_to_string(&path)?, text);

    // A restart is a fresh load of the file.
    let restarted =
        SessionIdentityDraft::of(Config::parse(&std::fs::read_to_string(&path)?)?.session_identity);
    assert_eq!(restarted.shown(), confirmed);
    Ok(())
}

/// The preferences beside the table, the comments in them and the keys this
/// build does not know are all still there after a confirm.
#[test]
fn unrelated_preferences_survive_a_confirm() -> Result<(), Box<dyn Error>> {
    let (_scratch, path) = profile("unrelated")?;
    let mut draft = draft()?;
    apply(
        &mut draft,
        &path,
        Report::Preview(SessionIdentityChange::Treatment(treatment(60))),
    );
    apply(&mut draft, &path, Report::Confirm);

    let text = std::fs::read_to_string(&path)?;
    for kept in [
        "theme = \"Nord\"",
        "# Kept by hand.",
        "indent = 20",
        "enabled = true",
        "future_key = \"keep\"",
    ] {
        assert!(text.contains(kept), "{kept} is gone: {text}");
    }
    assert!(text.contains("treatment = 60"), "{text}");
    Ok(())
}

/// A write the file refuses brings the committed values back and keeps the
/// values asked for, so the page's Retry re-attempts the same write.
#[test]
fn a_refused_write_offers_a_retry_that_writes_nothing_more() -> Result<(), Box<dyn Error>> {
    let (_scratch, path) = profile("refused")?;
    let mut draft = draft()?;
    let committed = draft.committed();
    // A colour JSON reads as a hex string the parser refuses, which is what a
    // tint control can hand the writer.
    apply(
        &mut draft,
        &path,
        Report::Preview(SessionIdentityChange::Tint(Tint::Custom(0xFFF_FFFF))),
    );
    let refused = draft.confirm(&path);
    assert!(refused.is_err(), "the write is refused");
    assert_eq!(draft.shown(), committed, "the committed values are back");
    assert!(draft.rejected().is_some(), "the page offers a retry");
    assert_eq!(std::fs::read_to_string(&path)?, PROFILE);

    // The retry asks for the same values again, and still writes nothing.
    apply(&mut draft, &path, Report::Retry);
    assert_eq!(draft.shown(), committed);
    assert_eq!(std::fs::read_to_string(&path)?, PROFILE);
    Ok(())
}
