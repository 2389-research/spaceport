//! What the page's reports do to the settings file: a preview and a dismissal
//! write nothing, a confirm writes the changed keys once, a restart reads them
//! back, unrelated preferences survive, and a refused write brings the
//! committed values back with a retry (PRD PF-02, T08).
#![allow(clippy::unwrap_used)]
use super::super::*;
use core::prelude::v1::test;
use spaceport_settings::Config;
use spaceport_settings::session_identity_draft::{SessionIdentityDraft, save};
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

/// The window's state: the draft the page draws, and the values a write asked
/// for, which a refused write keeps for the retry.
struct Window {
    draft: SessionIdentityDraft,
    asked: Option<SessionIdentity>,
}

impl Window {
    /// What the window answers a report with: a preview writes nothing, a
    /// confirm writes the shown values, and a retry writes the values the
    /// refused write kept.
    fn apply(&mut self, path: &Path, report: Report) {
        match report {
            Report::Preview(change) => {
                self.draft.preview(change);
            }
            Report::Confirm => {
                let wanted = self.draft.shown();
                // The page draws the file's values again at once, while the
                // write runs off the UI thread.
                self.draft.revert();
                self.asked = Some(wanted);
                self.land(path, wanted);
            }
            Report::Retry => {
                if let Some(wanted) = self.asked {
                    self.land(path, wanted);
                }
            }
            // Typing a tint is the window's field, not the draft's own change.
            Report::TypeTint => {}
        }
    }

    /// Writes `wanted` over the file's values, and keeps it for a retry when
    /// the write is refused.
    fn land(&mut self, path: &Path, wanted: SessionIdentity) {
        if save(path, &self.draft.committed(), &wanted).is_ok() {
            self.draft.saved(wanted);
            self.asked = None;
        }
    }
}

fn window() -> Result<Window, Box<dyn Error>> {
    Ok(Window {
        draft: SessionIdentityDraft::of(Config::parse(PROFILE)?.session_identity),
        asked: None,
    })
}

fn treatment(id: u8) -> Treatment {
    Treatment::new(id).unwrap()
}

/// Hovering and arrowing through the treatments, then dismissing the page,
/// leaves the file exactly as it was.
#[test]
fn a_preview_and_a_dismissal_write_nothing() -> Result<(), Box<dyn Error>> {
    let (_scratch, path) = profile("preview")?;
    let mut window = window()?;
    let committed = window.draft.committed();
    for report in [
        Report::Preview(SessionIdentityChange::Treatment(treatment(40))),
        Report::Preview(SessionIdentityChange::Show(false)),
        Report::Preview(SessionIdentityChange::ColorMode(ColorMode::Tinted)),
    ] {
        window.apply(&path, report);
    }
    assert!(window.draft.previewing());
    assert_eq!(
        std::fs::read_to_string(&path)?,
        PROFILE,
        "a preview writes nothing"
    );

    // Escape, focus loss or closing the page.
    window.draft.revert();
    assert_eq!(window.draft.shown(), committed);
    assert_eq!(std::fs::read_to_string(&path)?, PROFILE);
    Ok(())
}

/// A confirm writes the keys that changed, once, and a restart reads them back.
#[test]
fn a_confirm_writes_the_changed_keys_once_and_a_restart_reads_them() -> Result<(), Box<dyn Error>> {
    let (_scratch, path) = profile("confirm")?;
    let mut window = window()?;
    window.apply(
        &path,
        Report::Preview(SessionIdentityChange::StartingSize(StartingSize::Tab)),
    );
    window.apply(
        &path,
        Report::Preview(SessionIdentityChange::Motion(Motion::Still)),
    );
    window.apply(&path, Report::Confirm);

    let text = std::fs::read_to_string(&path)?;
    let confirmed = Config::parse(&text)?.session_identity;
    assert_eq!(confirmed.starting_size, StartingSize::Tab);
    assert_eq!(confirmed.motion, Motion::Still);
    assert_eq!(
        confirmed.treatment.id(),
        12,
        "an unchanged key is untouched"
    );
    assert!(!window.draft.previewing());
    assert!(window.asked.is_none());

    // A second confirm has nothing left to write.
    window.apply(&path, Report::Confirm);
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
    let mut window = window()?;
    window.apply(
        &path,
        Report::Preview(SessionIdentityChange::Treatment(treatment(60))),
    );
    window.apply(&path, Report::Confirm);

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

/// A write the file refuses brings the committed values back, keeps the values
/// asked for, and writes them when the retry asks again.
#[test]
fn a_refused_write_offers_a_retry_that_re_attempts_it() -> Result<(), Box<dyn Error>> {
    let (_scratch, path) = profile("refused")?;
    let mut window = window()?;
    let committed = window.draft.committed();
    // A colour JSON reads as a hex string the parser refuses, which is what a
    // tint control can hand the writer.
    window.apply(
        &path,
        Report::Preview(SessionIdentityChange::Tint(Tint::Custom(0xFFF_FFFF))),
    );
    window.apply(&path, Report::Confirm);
    assert_eq!(
        window.draft.shown(),
        committed,
        "the committed values are back"
    );
    assert!(window.asked.is_some(), "the page offers a retry");
    assert_eq!(std::fs::read_to_string(&path)?, PROFILE);

    // The retry asks for the same values again, and is refused again.
    window.apply(&path, Report::Retry);
    assert_eq!(std::fs::read_to_string(&path)?, PROFILE);
    assert!(window.asked.is_some());

    // A colour the writer accepts lands when the person confirms it.
    window.apply(
        &path,
        Report::Preview(SessionIdentityChange::Tint(Tint::Custom(0x00_8353))),
    );
    window.apply(&path, Report::Confirm);
    assert!(window.asked.is_none());
    let text = std::fs::read_to_string(&path)?;
    assert_eq!(
        Config::parse(&text)?.session_identity.tint,
        Tint::Custom(0x00_8353)
    );
    Ok(())
}
