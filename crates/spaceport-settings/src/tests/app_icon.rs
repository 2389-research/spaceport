use super::*;
use crate::preferences::Preference;

#[test]
fn app_icons_load_by_name_and_read_anything_else_as_the_default() -> anyhow::Result<()> {
    assert_eq!(Config::default().app_icon, AppIcon::Default);
    assert_eq!(Config::parse("")?.app_icon, AppIcon::Default);
    assert_eq!(Config::parse(DEFAULT_CONFIG)?.app_icon, AppIcon::Default);
    for &icon in AppIcon::ALL {
        assert_eq!(
            Config::parse(&format!("app_icon = \"{}\"", icon.name()))?.app_icon,
            icon
        );
    }
    // A name a newer build writes, and a value of the wrong type, both leave
    // the default in place instead of stopping the rest of the file loading.
    for text in [
        "app_icon = 'polar-bear'",
        "app_icon = 3",
        "app_icon = true",
        "app_icon = ['green-alien']",
        "[app_icon]\nname = 'green-alien'",
    ] {
        let config = Config::parse(&format!("theme = 'Nord'\n{text}"))?;
        assert_eq!(config.app_icon, AppIcon::Default, "{text}");
        assert_eq!(config.theme, "Nord", "{text}");
    }
    Ok(())
}

#[test]
fn every_app_icon_name_and_message_is_unique() {
    let mut names: Vec<_> = AppIcon::ALL.iter().map(|icon| icon.name()).collect();
    let mut messages: Vec<_> = AppIcon::ALL.iter().map(|icon| icon.message()).collect();
    let mut descriptions: Vec<_> = AppIcon::ALL.iter().map(|icon| icon.description()).collect();
    for list in [&mut names, &mut messages, &mut descriptions] {
        list.sort_unstable();
        let count = list.len();
        list.dedup();
        assert_eq!(list.len(), count);
    }
    assert_eq!(names.len(), AppIcon::ALL.len());
    // The default is the first choice the picker offers.
    assert_eq!(AppIcon::ALL.first(), Some(&AppIcon::Default));
}

#[test]
fn each_app_icon_saves_in_place_and_loads_back() -> anyhow::Result<()> {
    let temp = TempDirectory::new()?;
    let path = temp.0.join("local.toml");
    fs::write(&path, "# personal\nlayout = 'orca' # mode\n")?;
    for &icon in AppIcon::ALL {
        Config::save_preference_path(Preference::AppIcon(icon), &path)?;
        let text = fs::read_to_string(&path)?;
        assert!(text.contains("# personal") && text.contains("# mode"));
        assert!(text.contains(&format!("app_icon = \"{}\"", icon.name())));
        assert_eq!(Config::parse(&text)?.app_icon, icon);
    }
    Ok(())
}
