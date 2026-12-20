//! A `[session_identity]` draft previews without writing, and the one save
//! writes only the keys a confirm changed and leaves a refused file untouched
//! (PRD PF-02).
use super::*;
use crate::session_identity_draft::save;

/// A profile with the identity on at treatment 12, other preferences beside
/// it, and a key this build does not know, as a person's file can hold.
const PROFILE: &str = "\
theme = \"Nord\"
[sidebar]
indent = 20
[session_identity]
enabled = true
treatment = 12
future_key = \"keep\"
";

/// A directory holding a copy of [`PROFILE`], and the file's path.
fn profile() -> anyhow::Result<(tempfile::TempDir, PathBuf)> {
    let directory = tempfile::tempdir()?;
    let path = directory.path().join("config.local.toml");
    fs::write(&path, PROFILE)?;
    Ok((directory, path))
}

/// A draft of [`PROFILE`] as the app loads it.
fn draft() -> anyhow::Result<SessionIdentityDraft> {
    Ok(SessionIdentityDraft::of(
        Config::parse(PROFILE)?.session_identity,
    ))
}

/// Treatment `id`, which is a stable ID from 1 to 75.
fn treatment(id: u8) -> Treatment {
    Treatment::new(id).unwrap()
}

#[test]
fn a_preview_writes_nothing_and_its_confirm_writes_the_key_it_changed() -> anyhow::Result<()> {
    let (_directory, path) = profile()?;
    let mut draft = draft()?;
    // Hovering another style, or arrowing to it, draws it and writes nothing.
    assert!(draft.preview(SessionIdentityChange::Treatment(treatment(40))));
    assert_eq!(draft.shown().treatment.id(), 40);
    assert_eq!(
        fs::read_to_string(&path)?,
        PROFILE,
        "a preview writes nothing"
    );

    // Enter, or the confirm control: the window writes the shown values.
    let wanted = draft.shown();
    save(&path, &draft.committed(), &wanted)?;
    draft.saved(wanted);

    let text = fs::read_to_string(&path)?;
    assert_eq!(text.matches("treatment = 40").count(), 1, "{text}");
    assert_eq!(Config::parse(&text)?.session_identity.treatment.id(), 40);
    // Every other key and table is as the file had it.
    assert!(text.contains("theme = \"Nord\""), "{text}");
    assert!(text.contains("indent = 20"), "{text}");
    assert!(text.contains("enabled = true"), "{text}");
    assert!(text.contains("future_key = \"keep\""), "{text}");

    // A second confirm changes nothing, so it writes nothing.
    save(&path, &draft.committed(), &draft.committed())?;
    assert_eq!(fs::read_to_string(&path)?, text);
    Ok(())
}

#[test]
fn a_dismissal_restores_the_file_s_appearance_without_writing() -> anyhow::Result<()> {
    let (_directory, path) = profile()?;
    let mut draft = draft()?;
    let committed = draft.committed();
    draft.preview(SessionIdentityChange::Treatment(treatment(40)));
    draft.preview(SessionIdentityChange::ColorMode(ColorMode::Monochrome));
    assert!(draft.previewing());

    // Escape, focus loss or closing the page.
    draft.revert();
    assert_eq!(draft.shown(), committed, "the committed values come back");
    assert!(!draft.previewing());
    assert_eq!(fs::read_to_string(&path)?, PROFILE);
    Ok(())
}

#[test]
fn a_restart_shows_the_confirmed_values() -> anyhow::Result<()> {
    let (_directory, path) = profile()?;
    let mut draft = draft()?;
    draft.preview(SessionIdentityChange::Show(false));
    draft.preview(SessionIdentityChange::StartingSize(StartingSize::Tab));
    draft.preview(SessionIdentityChange::Motion(Motion::Still));
    let wanted = draft.shown();
    save(&path, &draft.committed(), &wanted)?;
    draft.saved(wanted);

    // A restart is a fresh load of the file.
    let restarted =
        SessionIdentityDraft::of(Config::parse(&fs::read_to_string(&path)?)?.session_identity);
    assert_eq!(restarted.shown(), draft.committed());
    assert!(!restarted.shown().enabled);
    assert_eq!(restarted.shown().starting_size, StartingSize::Tab);
    assert_eq!(restarted.shown().motion, Motion::Still);
    assert_eq!(restarted.shown().treatment.id(), 12);
    Ok(())
}

#[test]
fn a_profile_with_no_session_identity_table_shows_off() -> anyhow::Result<()> {
    let directory = tempfile::tempdir()?;
    let path = directory.path().join("config.local.toml");
    fs::write(&path, "theme = \"Nord\"\n")?;
    let identity = Config::parse(&fs::read_to_string(&path)?)?.session_identity;
    assert!(!identity.enabled, "the shipped default is off");

    let mut draft = SessionIdentityDraft::of(identity);
    assert!(draft.preview(SessionIdentityChange::Show(true)));
    assert_eq!(
        fs::read_to_string(&path)?,
        "theme = \"Nord\"\n",
        "turning it on is a preview until it is confirmed"
    );
    let wanted = draft.shown();
    save(&path, &draft.committed(), &wanted)?;

    let text = fs::read_to_string(&path)?;
    assert!(
        text.contains("[session_identity]\nenabled = true"),
        "{text}"
    );
    assert!(
        !text.contains("treatment"),
        "only the changed key is written: {text}"
    );
    assert!(text.contains("theme = \"Nord\""), "{text}");
    assert!(Config::parse(&text)?.session_identity.enabled);
    Ok(())
}

#[test]
fn a_malformed_colour_is_refused_and_the_file_keeps_its_values() -> anyhow::Result<()> {
    let (_directory, path) = profile()?;
    let mut draft = draft()?;
    let committed = draft.committed();
    draft.preview(SessionIdentityChange::Tint(Tint::Custom(0xFFF_FFFF)));
    assert!(
        save(&path, &committed, &draft.shown()).is_err(),
        "a colour JSON reads as hex"
    );
    draft.revert();
    assert_eq!(draft.shown(), committed);
    assert_eq!(fs::read_to_string(&path)?, PROFILE);
    Ok(())
}

/// A folder the process cannot write into refuses the write; the profile comes
/// back intact, and the retry that uses the same values lands once the folder
/// is writable again.
#[cfg(unix)]
#[test]
fn a_refused_write_keeps_the_file_and_a_retry_writes_the_same_values() -> anyhow::Result<()> {
    use std::os::unix::fs::PermissionsExt;

    let directory = tempfile::tempdir()?;
    let folder = directory.path().join("locked");
    fs::create_dir(&folder)?;
    let path = folder.join("config.local.toml");
    fs::write(&path, PROFILE)?;
    let mut draft = draft()?;
    let committed = draft.committed();
    draft.preview(SessionIdentityChange::Treatment(treatment(40)));

    fs::set_permissions(&folder, fs::Permissions::from_mode(0o555))?;
    // A process that may write anyway, such as root, cannot simulate the
    // refusal here: the folder's mode does not bind it.
    if tempfile::NamedTempFile::new_in(&folder).is_ok() {
        fs::set_permissions(&folder, fs::Permissions::from_mode(0o755))?;
        return Ok(());
    }
    let wanted = draft.shown();
    let refused = save(&path, &committed, &wanted);
    fs::set_permissions(&folder, fs::Permissions::from_mode(0o755))?;

    assert!(refused.is_err(), "a refused write is reported");
    assert_eq!(fs::read_to_string(&path)?, PROFILE, "the file is as it was");
    draft.revert();
    assert_eq!(draft.shown(), committed, "the committed values come back");

    // The retry asks for the same values again, and lands.
    save(&path, &committed, &wanted)?;
    let text = fs::read_to_string(&path)?;
    assert_eq!(Config::parse(&text)?.session_identity.treatment.id(), 40);
    Ok(())
}
