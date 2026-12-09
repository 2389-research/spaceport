//! The `/proc` files a Linux host is sampled from, and what a malformed one
//! says.
use super::*;

/// A real `/proc/stat` first line and the `/proc/meminfo` lines the step
/// prints, from a busy workstation.
const LINUX: &str = "cpu  483212 1201 183472 18473920 10922 0 4891 0 0 0\n\
MemTotal:       32595824 kB\n\
MemAvailable:   19847236 kB\n\
MemFree:         1420820 kB\n\
Buffers:          523840 kB\n\
Cached:         15234112 kB\n";

#[test]
fn linux_counters_and_meminfo_become_one_sample() {
    let sample = parse(LINUX).unwrap();
    // user, nice, system, idle, iowait, irq, softirq, and steal, of which idle
    // and iowait are the time the machine had to spare.
    let total = 483212 + 1201 + 183472 + 18473920 + 10922 + 4891;
    assert_eq!(
        sample.cpu,
        Some(Cpu::Counted {
            busy: total - 18473920 - 10922,
            total,
        })
    );
    let Memory::Percent(percent) = sample.memory else {
        panic!("a Linux host reports memory as a percentage");
    };
    // Memory in use is what the kernel cannot hand to a new program.
    assert!((percent - 39.1).abs() < 0.1, "{percent}");
}

#[test]
fn two_linux_samples_make_a_percentage() {
    let first =
        parse("cpu  100 0 100 800 0 0 0 0 0 0\nMemTotal: 1000 kB\nMemAvailable: 500 kB\n").unwrap();
    let (start, counters) = first.load(None);
    // One reading says how busy the machine has been since it booted, which is
    // not how busy it is now.
    assert_eq!(start.cpu, None);
    assert_eq!(start.memory, Memory::Percent(50.));
    let second =
        parse("cpu  110 0 110 880 0 0 0 0 0 0\nMemTotal: 1000 kB\nMemAvailable: 500 kB\n").unwrap();
    let (load, _) = second.load(counters);
    // 20 busy jiffies of the 100 that passed since the first sample.
    assert_eq!(load.cpu, Some(20.));
}

#[test]
fn a_rebooted_host_reports_no_cpu_until_two_samples_agree() {
    let before =
        parse("cpu  110 0 110 880 0 0 0 0 0 0\nMemTotal: 1000 kB\nMemAvailable: 900 kB\n").unwrap();
    let (_, counters) = before.load(None);
    // A third of the counters it had: the machine restarted, so they cannot be
    // compared with the ones before, rather than reading as an idle machine.
    let after =
        parse("cpu  10 0 10 80 0 0 0 0 0 0\nMemTotal: 1000 kB\nMemAvailable: 900 kB\n").unwrap();
    let (load, counters) = after.load(counters);
    assert_eq!(load.cpu, None);
    let next =
        parse("cpu  20 0 20 160 0 0 0 0 0 0\nMemTotal: 1000 kB\nMemAvailable: 900 kB\n").unwrap();
    let (load, _) = next.load(counters);
    assert_eq!(load.cpu, Some(20.));
}

#[test]
fn an_older_kernel_counts_free_buffer_and_cache_pages() {
    let sample = parse(
        "MemTotal:  1000 kB\nMemFree:  100 kB\nBuffers:  100 kB\nCached:  300 kB\n\
         cpu  10 0 10 80 0 0 0 0 0 0\n",
    )
    .unwrap();
    assert_eq!(sample.memory, Memory::Percent(50.));
}

#[test]
fn memory_without_a_total_is_unknown() {
    let sample = parse("cpu  10 0 10 80 0 0 0 0 0 0\nMemAvailable: 500 kB\n").unwrap();
    assert_eq!(sample.memory, Memory::Unavailable);
}

#[test]
fn a_malformed_counter_is_unknown_rather_than_idle() {
    for text in [
        // A field that is not a number.
        "cpu  one 2 3 4 5 6 7 8",
        // Too few fields to know the idle time.
        "cpu  1 2 3",
        // Every counter zero, which is a file mid-write, not an idle machine.
        "cpu  0 0 0 0 0 0 0 0",
        // One core's line, which says nothing about the whole machine.
        "cpu7  10 0 10 80 0 0 0 0 0 0",
    ] {
        let sample = parse(&format!(
            "{text}\nMemTotal: 1000 kB\nMemAvailable: 900 kB\n"
        ))
        .unwrap();
        assert_eq!(sample.cpu, None, "{text}");
    }
}

#[test]
fn a_meminfo_value_that_is_not_a_number_is_ignored() {
    let sample =
        parse("cpu  10 0 10 80 0 0 0 0 0 0\nMemTotal: plenty kB\nMemAvailable: 900 kB\n").unwrap();
    assert_eq!(sample.memory, Memory::Unavailable);
}

#[test]
fn counters_too_large_to_add_are_unknown_rather_than_garbage() {
    // A hostile or broken host reports counter values near u64::MAX. The sums
    // must not overflow into a plausible-looking percentage: the reading
    // degrades to unknown instead.
    let huge = u64::MAX.to_string();
    // Every counter at its ceiling: the sum overflows, so the line is
    // unreadable rather than a machine that has been busy for 584 million
    // years.
    let parsed = parse(&format!(
        "cpu  {huge} {huge} {huge} {huge} {huge} {huge} {huge} {huge}\n\
         MemTotal: {huge} kB\nMemFree: {huge} kB\nBuffers: {huge} kB\nCached: {huge} kB\n"
    ));
    assert!(
        matches!(parsed, Err(Error::Unreadable) | Ok(_)),
        "{parsed:?}"
    );
    if let Ok(sample) = parsed {
        assert_eq!(sample.cpu, None);
        assert_eq!(sample.memory, Memory::Unavailable);
    }

    // Even one overflowing pair poisons the sum it belongs to.
    let parsed = parse(&format!(
        "cpu  1 2 3 4 5 6 7 {huge}\nMemTotal: 1000 kB\nMemAvailable: 900 kB\n"
    ));
    assert!(
        matches!(parsed, Err(Error::Unreadable) | Ok(_)),
        "{parsed:?}"
    );
    if let Ok(sample) = parsed {
        assert_eq!(sample.cpu, None);
        assert_eq!(sample.memory, Memory::Percent(10.));
    }
}

#[test]
fn an_inverted_report_is_unknown_rather_than_idle() {
    // A host whose busy count goes backwards, or whose free memory exceeds
    // its total, is reporting nonsense: neither may read as a healthy zero.
    let (first, counters) =
        parse("cpu  100 0 100 800 0 0 0 0 0 0\nMemTotal: 1000 kB\nMemAvailable: 500 kB\n")
            .unwrap()
            .load(None);
    assert_eq!(first.memory, Memory::Percent(50.));
    let (load, _) = parse("cpu  90 0 90 780 0 0 0 0 0 0\nMemTotal: 1000 kB\nMemFree: 1200 kB\n")
        .unwrap()
        .load(counters);
    assert_eq!(load.cpu, None, "counters that went backwards are not 0%");
    assert_eq!(
        load.memory,
        Memory::Unavailable,
        "free beyond total is not 0%"
    );
}
