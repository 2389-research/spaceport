use super::*;

/// Points the scripts at a private config path. The assignment precedes
/// the scripts' own default, so `$HOME` is untouched.
fn prefix(path: &std::path::Path) -> String {
    format!(
        "HERDR_CONFIG_PATH={}\n",
        shell_quote(&path.to_string_lossy())
    )
}

fn read(path: &std::path::Path) -> Result<RemotePaneHistory, Error> {
    RemotePaneHistory::read(ScriptHost::Local, &prefix(path), &AtomicBool::new(false))
}

#[test]
fn a_missing_config_reads_off() -> anyhow::Result<()> {
    let temp = tempfile::tempdir()?;
    let path = temp.path().join("herdr").join("config.toml");
    let missing = read(&path)?;
    assert!(!missing.enabled);
    // Reading creates nothing.
    assert!(!temp.path().join("herdr").exists());
    Ok(())
}

#[test]
fn an_existing_config_reads_its_switch() -> anyhow::Result<()> {
    let temp = tempfile::tempdir()?;
    let path = temp.path().join("config.toml");
    std::fs::write(&path, "[experimental]\npane_history = true\n")?;
    assert!(read(&path)?.enabled);
    std::fs::write(&path, "[experimental]\npane_history = false\n")?;
    assert!(!read(&path)?.enabled);
    Ok(())
}

#[test]
fn symlinks_and_directories_are_refused() -> anyhow::Result<()> {
    let temp = tempfile::tempdir()?;
    let target = temp.path().join("target.toml");
    std::fs::write(&target, "[experimental]\npane_history = true\n")?;
    let link = temp.path().join("config.toml");
    std::os::unix::fs::symlink(&target, &link)?;
    assert!(matches!(read(&link), Err(Error::RemoteUnsafePath)));

    let directory = temp.path().join("directory");
    std::fs::create_dir(&directory)?;
    assert!(matches!(read(&directory), Err(Error::RemoteUnsafePath)));
    Ok(())
}

#[test]
fn oversized_and_non_utf8_configs_are_refused() -> anyhow::Result<()> {
    let temp = tempfile::tempdir()?;
    let path = temp.path().join("config.toml");
    std::fs::write(&path, "#".repeat(LIMIT as usize + 1))?;
    assert!(matches!(read(&path), Err(Error::RemoteTooLarge)));
    std::fs::write(&path, [b'#', 0xff, b'\n'])?;
    assert!(matches!(read(&path), Err(Error::RemoteUtf8(_))));
    Ok(())
}

fn assert_host_config(error: &Error) {
    let text = error.to_string();
    assert!(text.contains("host's Herdr config.toml"), "{text}");
    assert!(!text.contains("view.toml"), "{text}");
}

#[test]
fn malformed_toml_names_the_hosts_config() -> anyhow::Result<()> {
    let error = RemotePaneHistory::parse(Some("[broken".into()))
        .err()
        .ok_or_else(|| anyhow::anyhow!("parsed malformed TOML"))?;
    assert!(std::error::Error::source(&error).is_some_and(|cause| cause.is::<toml::de::Error>()));
    assert_host_config(&error);
    Ok(())
}
