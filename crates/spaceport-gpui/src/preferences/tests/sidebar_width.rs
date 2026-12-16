//! A stored sidebar width this build cannot use drops only itself.
use super::*;

#[core::prelude::v1::test]
fn an_invalid_stored_width_falls_back_and_keeps_the_rest_of_the_file() {
    let directory = TestDirectory::new();
    let path = directory.0.join("preferences.json");
    let expected = Chrome {
        sidebar_width: None,
        sidebar_split: Some(0.4),
        agent_sort: Some(AgentSort::Priority),
        device_order: vec!["ssh:a".into()],
        ..Chrome::default()
    };
    for width in ["0", "-1", "\"200\"", "true", "1e100", "1e-100", "[]", "{}"] {
        fs::write(
            &path,
            format!(
                r#"{{"sidebar_width_px":{width},"sidebar_split":0.4,"agent_sort_manual":"priority","device_order":["ssh:a"]}}"#
            ),
        )
        .unwrap();
        let read = read_chrome(&path).unwrap();
        assert_eq!(read, expected, "{width}");
        // The rest of the file still reaches the window.
        let mut preferences = Preferences::start(Ok(path.clone()));
        assert_eq!(await_loaded(&mut preferences), expected, "{width}");
    }
}
