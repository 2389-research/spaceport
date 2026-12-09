//! `top`'s CPU line and `sysctl`'s memory pressure level, as macOS prints
//! them, and what a malformed one says.
use super::*;

/// A real `top -l 1 -n 0` CPU line and pressure level from a laptop at rest.
const MACOS: &str = "CPU usage: 17.60% user, 14.3% sys, 68.36% idle \n1\n";

#[test]
fn top_and_sysctl_become_one_sample() {
    let sample = parse(MACOS).unwrap();
    let Some(Cpu::Percent(percent)) = sample.cpu else {
        panic!("top prints the CPU use it measured");
    };
    // The user and system time is the work the machine did.
    assert!((percent - 31.9).abs() < 0.01, "{percent}");
    assert_eq!(sample.memory, Memory::Pressure(MemoryPressure::Normal));
}

#[test]
fn every_level_sysctl_reports_names_its_pressure() {
    for (level, pressure) in [
        ("1", MemoryPressure::Normal),
        ("2", MemoryPressure::Warn),
        ("4", MemoryPressure::Critical),
    ] {
        let sample = parse(&format!(
            "CPU usage: 4.16% user, 5.32% sys, 90.5% idle\n{level}\n"
        ))
        .unwrap();
        assert_eq!(sample.memory, Memory::Pressure(pressure), "{level}");
    }
}

#[test]
fn a_level_this_app_does_not_know_keeps_memory_unknown() {
    for level in ["0", "3", "5", "-1", "urgent", ""] {
        let sample = parse(&format!(
            "CPU usage: 4.16% user, 5.32% sys, 90.5% idle\n{level}\n"
        ))
        .unwrap();
        assert_eq!(sample.memory, Memory::Unavailable, "{level:?}");
    }
}

#[test]
fn a_malformed_cpu_line_is_unknown_rather_than_idle() {
    for line in [
        "CPU usage: high% user, 5% sys, 90% idle",
        // One field only, so the system time is missing.
        "CPU usage: 4.16% user",
        "CPU usage:",
        // A percentage no machine can report.
        "CPU usage: 120% user, 30% sys, 0% idle",
        "CPU: 4.16% user, 5.32% sys",
    ] {
        let sample = parse(&format!("{line}\n1\n")).unwrap();
        assert_eq!(sample.cpu, None, "{line}");
        // The pressure level still reads, so the row says what it knows.
        assert_eq!(sample.memory, Memory::Pressure(MemoryPressure::Normal));
    }
}

#[test]
fn rounding_past_a_hundred_is_clamped_rather_than_dropped() {
    let sample = parse("CPU usage: 90.6% user, 9.6% sys, 0% idle\n1\n").unwrap();
    assert_eq!(sample.cpu, Some(Cpu::Percent(100.)));
}
