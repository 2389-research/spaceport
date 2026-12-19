//! A locked ambient lane is remembered with the rest of the chrome.
use super::*;

#[core::prelude::v1::test]
fn the_ambient_lane_round_trips_including_its_bounds_and_the_dynamic_lane() {
    let directory = TestDirectory::new();
    let path = directory.0.join("preferences.json");
    for sidebar_ambient_lane in [
        Some(AMBIENT_LANE_MIN),
        Some(160.),
        Some(AMBIENT_LANE_MAX),
        None,
    ] {
        let chrome = Chrome {
            sidebar_width: Some(240.0),
            sidebar_ambient_lane,
            ..Chrome::default()
        };
        write_chrome(&path, chrome.clone()).unwrap();
        let stored: serde_json::Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        assert_eq!(
            stored["sidebar_ambient_lane"],
            serde_json::json!(sidebar_ambient_lane),
            "{sidebar_ambient_lane:?}"
        );
        assert_eq!(read_chrome(&path).unwrap(), chrome);
    }
}

#[core::prelude::v1::test]
fn an_unusable_ambient_lane_is_forgotten_and_the_rest_of_the_file_kept() {
    let directory = TestDirectory::new();
    let path = directory.0.join("preferences.json");
    let expected = Chrome {
        sidebar_width: Some(240.0),
        sidebar_split: Some(0.4),
        sidebar_ambient_lane: None,
        agent_sort: Some(AgentSort::Priority),
        ..Chrome::default()
    };
    for lane in [
        "null", "0", "-1", "55", "401", "1e100", "1e-100", "\"160\"", "true", "[]", "{}",
    ] {
        fs::write(
            &path,
            format!(
                r#"{{"sidebar_width_px":240,"sidebar_split":0.4,"sidebar_ambient_lane":{lane},"agent_sort_manual":"priority"}}"#
            ),
        )
        .unwrap();
        assert_eq!(read_chrome(&path).unwrap(), expected, "{lane}");
    }
    // A frame this build cannot draw is never written, and the file it is in
    // still reads as the dynamic lane.
    for lane in [
        f32::NAN,
        f32::INFINITY,
        f32::NEG_INFINITY,
        AMBIENT_LANE_MIN - 1.,
        AMBIENT_LANE_MAX + 1.,
    ] {
        write_chrome(
            &path,
            Chrome {
                sidebar_ambient_lane: Some(lane),
                ..expected.clone()
            },
        )
        .unwrap();
        assert_eq!(read_chrome(&path).unwrap(), expected, "{lane}");
    }
}
