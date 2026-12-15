use super::*;

#[test]
fn finite_opacity_loads_within_the_slider_range() -> anyhow::Result<()> {
    for (input, expected) in [
        ("-0.1", 0.1),
        ("0.0", 0.1),
        ("0.05", 0.1),
        ("0.1", 0.1),
        ("0.725", 0.725),
        ("1.0", 1.0),
        ("1.5", 1.0),
    ] {
        let config = Config::parse(&format!("[backdrop]\nopacity = {input}\n"))?;
        assert_eq!(config.backdrop.opacity, expected, "opacity = {input}");
    }
    Ok(())
}

#[test]
fn startup_and_reload_clamp_opacity_without_rewriting_the_override() -> anyhow::Result<()> {
    let directory = tempfile::tempdir()?;
    let path = directory.path().join("config.toml");
    let local = path.with_extension("local.toml");
    let view = directory.path().join("view.toml");
    let text = "[backdrop]\nopacity = 0.05 # personal setting\n";
    fs::write(&local, text)?;
    assert_eq!(
        Config::load_startup_path(&path, &view)?.backdrop.opacity,
        0.1
    );
    assert_eq!(Config::load_path(&path, &view)?.backdrop.opacity, 0.1);
    assert_eq!(fs::read_to_string(&local)?, text);
    Ok(())
}

#[test]
fn cli_refuses_out_of_range_opacity_without_changing_the_file() -> anyhow::Result<()> {
    let directory = tempfile::tempdir()?;
    let local = directory.path().join("config.local.toml");
    let view = directory.path().join("view.toml");
    let before = "# Mine\n[backdrop]\nopacity = 0.8 # keep\n";
    fs::write(&local, before)?;
    for (key, value) in [
        ("backdrop.opacity", "1.5"),
        ("backdrop.opacity", "-0.1"),
        ("backdrop", "{ opacity = 1.5, blur = true }"),
    ] {
        let result = Config::edit_key_at(&local, &view, key, Some(parse_value(value)));
        assert!(
            matches!(
                result,
                Err(Error::InvalidBackdrop(BackdropProblem::Opacity))
            ),
            "{key} = {value}: {result:?}"
        );
        assert_eq!(fs::read(&local)?, before.as_bytes());
    }
    Config::edit_key_at(&local, &view, "backdrop.opacity", Some(parse_value("0.05")))?;
    assert_eq!(fs::read_to_string(&local)?, before.replace("0.8", "0.05"));
    Ok(())
}

#[test]
fn opacity_edits_below_the_slider_minimum_still_save_as_entered() -> anyhow::Result<()> {
    let (_, value) = Edit::Opacity(0.05).entry()?;
    assert_eq!(value.and_then(|value| value.as_float()), Some(0.05));
    Ok(())
}
