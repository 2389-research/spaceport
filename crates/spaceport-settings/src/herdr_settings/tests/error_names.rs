use super::*;

fn view_message(error: &Error) -> String {
    let text = error.to_string();
    assert!(
        text.contains("Spaceport") && text.contains("view.toml"),
        "{text}"
    );
    assert!(
        !text.contains("Herdr") && !text.contains("config.toml"),
        "{text}"
    );
    text
}

#[test]
fn malformed_view_names_the_file_and_keeps_its_path() -> anyhow::Result<()> {
    let temp = tempfile::tempdir()?;
    let path = temp.path().join("view.toml");
    fs::write(&path, "[broken")?;
    let error = Settings::load_path(path.clone())
        .err()
        .ok_or_else(|| anyhow::anyhow!("loaded malformed view.toml"))?;
    assert!(error.to_string().contains(&path.display().to_string()));
    let Some(cause) = source(&error) else {
        anyhow::bail!("load error has no settings cause");
    };
    view_message(cause);
    Ok(())
}

#[test]
fn local_failures_name_spaceports_view_file() -> anyhow::Result<()> {
    view_message(&Error::Io(std::io::Error::other("read failed")));
    let edit_error = "[broken"
        .parse::<DocumentMut>()
        .err()
        .ok_or_else(|| anyhow::anyhow!("parsed malformed TOML"))?;
    view_message(&Error::Edit(edit_error));
    view_message(&Error::UnsafePath);
    assert!(view_message(&Error::TooLarge).contains("1 MiB"));
    assert_eq!(
        view_message(&Error::Theme("missing".into())),
        "unknown theme for Spaceport's view.toml: missing"
    );
    Ok(())
}

#[test]
fn non_table_view_edits_do_not_relabel_managed_config_errors() -> anyhow::Result<()> {
    let settings = Settings::parse_text("theme = 1")?;
    let error = settings
        .preview_theme("nord", false)
        .err()
        .ok_or_else(|| anyhow::anyhow!("previewed a theme from a non-table config"))?;
    let Some(cause) = source(&error) else {
        anyhow::bail!("preview error has no settings cause");
    };
    view_message(cause);
    assert!(
        !Error::Table("keybindings")
            .to_string()
            .contains("view.toml")
    );
    Ok(())
}

#[cfg(unix)]
#[test]
fn view_save_failures_keep_the_recovery_steps() {
    let failed = || std::io::Error::other("sync failed");
    assert!(view_message(&Error::Committed(failed())).contains("reload before saving again"));
    assert!(view_message(&Error::Conflict).contains("reload before saving"));
    assert!(view_message(&Error::Busy).contains("retry saving"));
    view_message(&Error::Cleanup {
        source: None,
        cleanup: failed(),
    });
}

#[cfg(unix)]
#[test]
fn insecure_view_permissions_name_the_offending_directory_and_fix() {
    let text = view_message(&Error::InsecurePermissions {
        path: PathBuf::from("/fixture/settings"),
        mode: 0o775,
    });
    for detail in ["/fixture/settings", "0775", "chmod go-w", "Reload settings"] {
        assert!(text.contains(detail), "{text}");
    }
}

#[cfg(windows)]
#[test]
fn windows_directs_manual_edits_to_view_toml() {
    let text = view_message(&Error::Unsupported);
    assert!(
        text.contains("Windows") && text.contains("edit view.toml manually"),
        "{text}"
    );
}
