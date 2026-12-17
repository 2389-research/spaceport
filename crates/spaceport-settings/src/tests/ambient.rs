use super::*;
use crate::Ambient;

#[test]
fn ambient_defaults_off_and_parses_every_style() -> anyhow::Result<()> {
    for config in [
        Config::default(),
        Config::parse("")?,
        Config::parse(DEFAULT_CONFIG)?,
        Config::parse("[sidebar]\nsize = 14")?,
    ] {
        assert_eq!(config.sidebar_style.ambient, Ambient::Off);
    }
    for (name, style) in [
        ("off", Ambient::Off),
        ("starfield", Ambient::Starfield),
        ("warp", Ambient::Warp),
        ("orbit", Ambient::Orbit),
    ] {
        assert_eq!(
            Config::parse(&format!("[sidebar]\nambient = \"{name}\""))?
                .sidebar_style
                .ambient,
            style
        );
    }
    Ok(())
}

#[test]
fn malformed_ambient_values_are_refused() -> anyhow::Result<()> {
    for bad in ["\"sparkle\"", "\"Starfield\"", "\"\"", "true", "3", "[]"] {
        let parsed = Config::parse(&format!("[sidebar]\nambient = {bad}"));
        assert!(parsed.is_err(), "{bad} parsed as {parsed:?}");
    }
    Ok(())
}

#[test]
fn ambient_styles_are_named_in_the_order_settings_shows_them() {
    assert_eq!(
        Ambient::ALL
            .iter()
            .map(|style| style.as_str())
            .collect::<Vec<_>>(),
        ["off", "starfield", "warp", "orbit"]
    );
    assert_eq!(Ambient::default(), Ambient::ALL[0]);
}
