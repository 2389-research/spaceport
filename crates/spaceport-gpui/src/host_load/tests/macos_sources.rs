//! `top`'s CPU lines and `sysctl`'s memory pressure level, as macOS prints
//! them, and what a malformed one says.
use super::*;

/// What `top -l 2 -n 0` prints from a laptop at rest: the first line averages
/// the time since it booted, and the second the interval after that. Only the
/// second says how busy the machine is now.
const MACOS: &str = "CPU usage: 12.99% user, 23.60% sys, 63.39% idle \n\
CPU usage: 7.77% user, 5.59% sys, 86.62% idle \n\
1\n";

/// The CPU use over the interval, once its line follows a first sample.
fn interval(line: &str) -> String {
    format!("CPU usage: 0.00% user, 0.00% sys, 100% idle\n{line}\n")
}

#[test]
fn the_interval_top_sample_and_sysctl_become_one_sample() {
    let sample = parse(MACOS).unwrap();
    let Some(Cpu::Percent(percent)) = sample.cpu else {
        panic!("top prints the CPU use it measured");
    };
    // The user and system time of the second sample is the work the machine
    // did over the interval, not since it booted.
    assert!((percent - 13.36).abs() < 0.01, "{percent}");
    assert_eq!(sample.memory, Memory::Pressure(MemoryPressure::Normal));
}

#[test]
fn a_lone_first_sample_is_not_used() {
    // A step cut short after `top`'s first line still has the since-boot
    // average in it, which says nothing about the machine now: the CPU stays
    // unknown rather than showing 36.6% as the present.
    let sample = parse("CPU usage: 12.99% user, 23.60% sys, 63.39% idle \n1\n").unwrap();
    assert_eq!(sample.cpu, None);
    // The pressure level still reads, so the row says what it knows.
    assert_eq!(sample.memory, Memory::Pressure(MemoryPressure::Normal));
}

#[test]
fn every_level_sysctl_reports_names_its_pressure() {
    for (level, pressure) in [
        ("1", MemoryPressure::Normal),
        ("2", MemoryPressure::Warn),
        ("4", MemoryPressure::Critical),
    ] {
        let second = "CPU usage: 4.16% user, 5.32% sys, 90.5% idle";
        let sample = parse(&format!("{}\n{level}\n", interval(second))).unwrap();
        assert_eq!(sample.memory, Memory::Pressure(pressure), "{level}");
    }
}

#[test]
fn a_level_this_app_does_not_know_keeps_memory_unknown() {
    for level in ["0", "3", "5", "-1", "urgent", ""] {
        let second = "CPU usage: 4.16% user, 5.32% sys, 90.5% idle";
        let sample = parse(&format!("{}\n{level}\n", interval(second))).unwrap();
        assert_eq!(sample.memory, Memory::Unavailable, "{level:?}");
        // The CPU line does not depend on the level.
        assert!(sample.cpu.is_some(), "{level:?}");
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
        let sample = parse(&format!("{}\n1\n", interval(line))).unwrap();
        assert_eq!(sample.cpu, None, "{line}");
        // The pressure level still reads, so the row says what it knows.
        assert_eq!(sample.memory, Memory::Pressure(MemoryPressure::Normal));
    }
}

#[test]
fn rounding_past_a_hundred_is_clamped_rather_than_dropped() {
    let sample = parse(&format!(
        "{}\n1\n",
        interval("CPU usage: 90.6% user, 9.6% sys, 0% idle")
    ))
    .unwrap();
    assert_eq!(sample.cpu, Some(Cpu::Percent(100.)));
}
