//! What a host's row says, and when it colours.
use super::*;
use crate::config::Theme;

#[test]
fn the_row_names_both_readings() {
    let theme = Theme::default();
    let shown = crate::host_load::summary(&load(12., Memory::Percent(34.)), &theme).unwrap();
    assert_eq!(shown.text.as_str(), "CPU 12% · MEM 34%");
    let pressure =
        crate::host_load::summary(&load(2., Memory::Pressure(MemoryPressure::Warn)), &theme)
            .unwrap();
    assert_eq!(pressure.text.as_str(), "CPU 2% · MEM warn");
}

#[test]
fn nothing_the_host_reported_is_not_shown() {
    let theme = Theme::default();
    assert!(crate::host_load::summary(&Load::default(), &theme).is_none());
}

#[test]
fn a_row_colours_only_past_a_threshold() {
    let theme = Theme::default();
    let (warm, hot) = (theme.ink(theme.palette[3]), theme.ink(theme.palette[1]));
    let color = |load: &Load, theme: &Theme| crate::host_load::summary(load, theme).unwrap().color;
    assert_eq!(color(&load(12., Memory::Percent(34.)), &theme), theme.muted);
    assert_eq!(color(&load(71., Memory::Percent(34.)), &theme), warm);
    assert_eq!(color(&load(91., Memory::Percent(34.)), &theme), hot);
    // Either reading can turn the row.
    assert_eq!(color(&load(12., Memory::Percent(91.)), &theme), hot);
    // A pressure level is already a judgment about the machine.
    let warned = load(12., Memory::Pressure(MemoryPressure::Warn));
    assert_eq!(color(&warned, &theme), warm);
    let critical = load(12., Memory::Pressure(MemoryPressure::Critical));
    assert_eq!(color(&critical, &theme), hot);
}

#[test]
fn a_half_read_host_shows_the_half_it_reported() {
    let theme = Theme::default();
    let cpu_only = Load {
        cpu: Some(42.),
        memory: Memory::Unavailable,
    };
    assert_eq!(
        crate::host_load::summary(&cpu_only, &theme)
            .unwrap()
            .text
            .as_str(),
        "CPU 42%"
    );
    let memory_only = Load {
        cpu: None,
        memory: Memory::Percent(84.),
    };
    assert_eq!(
        crate::host_load::summary(&memory_only, &theme)
            .unwrap()
            .text
            .as_str(),
        "MEM 84%"
    );
}
