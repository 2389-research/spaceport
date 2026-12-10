//! The step a host's shell runs to read its CPU and memory, and the text the
//! platform's own tools print.
//!
//! Linux answers from `/proc`, which every distribution has. macOS has neither
//! file: `top` prints the CPU use it measured, and `sysctl` names the memory
//! pressure level. A host of any other kind has no supported source and says so
//! rather than reporting an idle machine.
//!
//! `top`'s first sample covers the time since boot, so macOS asks it for two:
//! the second is the interval the machine just lived through, which is what a
//! reading of load means. That second sample costs another second or so of
//! `top` on each step, which the parent module's `STEP_TIMEOUT` still bounds.

use super::{Error, Load, Memory, MemoryPressure};

/// The first eight counters of `/proc/stat`'s `cpu` line: user, nice, system,
/// idle, iowait, irq, softirq, and steal. The guest counters after them repeat
/// user and nice, which are counted already.
const COUNTERS: usize = 8;
/// The counters a `cpu` line needs before its idle time is known: user, nice,
/// system, and idle.
const COUNTERS_REQUIRED: usize = 4;
/// How far past 100 a percentage may land and still be a machine: `top` prints
/// rounded fields, so 100.2% is rounding, while anything further off is a
/// reading that went wrong.
const PERCENT_SLACK: f32 = 1.;
/// Which of `top`'s `CPU usage:` lines measures the machine now: the first
/// covers the time since boot, and the second the interval since that sample.
const INTERVAL_SAMPLE: usize = 2;

/// Prints the platform's own CPU and memory text untagged: [`parse`] reads
/// `/proc`'s files, `top`'s CPU lines, and `sysctl`'s level as each prints them,
/// so a real sample and a test fixture are the same text. macOS asks `top` for
/// two samples because only the second one measures the interval; see the
/// module docs for what that costs. `N` says the host has no supported source.
/// The step runs in a long-lived shell, so it must not `exit`.
pub(crate) const COMMAND: &str = r#"case "$(uname -s 2>/dev/null)" in
    Linux)
        head -n 1 /proc/stat 2>/dev/null
        grep -E '^(MemTotal|MemAvailable|MemFree|Buffers|Cached):' /proc/meminfo 2>/dev/null
        ;;
    Darwin)
        top -l 2 -n 0 2>/dev/null | grep '^CPU usage'
        sysctl -n kern.memorystatus_vm_pressure_level 2>/dev/null
        ;;
    *)
        echo N
        ;;
esac"#;

/// CPU use as a host reported it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Cpu {
    /// Busy and total jiffies since boot, which two readings turn into a
    /// percentage.
    Counted { busy: u64, total: u64 },
    /// A percentage the host's own tool already worked out.
    Percent(f32),
}

/// One step's answer, before two CPU counters become a percentage.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Sample {
    pub cpu: Option<Cpu>,
    pub memory: Memory,
}

impl Sample {
    /// The load this sample shows, with its CPU counters turned into a
    /// percentage against `previous`'s, and the counters to carry into the next
    /// sample.
    pub(crate) fn load(&self, previous: Option<Cpu>) -> (Load, Option<Cpu>) {
        let (cpu, counters) = match self.cpu {
            Some(Cpu::Percent(percent)) => (Some(percent), None),
            Some(counted @ Cpu::Counted { .. }) => (counted.over(previous), Some(counted)),
            None => (None, None),
        };
        (
            Load {
                cpu,
                memory: self.memory,
            },
            counters,
        )
    }
}

impl Cpu {
    /// The percentage of CPU this reading shows against `previous`: the share
    /// of the time that passed between them. None until two readings of one
    /// boot are known, so a reboot, whose counters start again, reads as
    /// unknown rather than as an idle machine.
    fn over(self, previous: Option<Cpu>) -> Option<f32> {
        let (
            Self::Counted { busy, total },
            Some(Self::Counted {
                busy: was,
                total: was_total,
            }),
        ) = (self, previous)
        else {
            return None;
        };
        let elapsed = total
            .checked_sub(was_total)
            .filter(|elapsed| *elapsed > 0)?;
        // A host whose busy count went backwards is reporting nonsense, which
        // is unknown rather than an idle machine.
        let busy_elapsed = busy.checked_sub(was)?;
        bounded(busy_elapsed as f32 / elapsed as f32 * 100.)
    }
}

/// Parses what [`COMMAND`] printed.
pub(crate) fn parse(text: &str) -> Result<Sample, Error> {
    let mut sample = Sample::default();
    let mut memory = Meminfo::default();
    let mut top_lines = 0;
    for line in text.lines() {
        let line = line.trim_end();
        if line == "N" {
            return Err(Error::Unsupported);
        } else if let Some(counted) = counted(line) {
            sample.cpu = Some(counted);
        } else if let Some((key, value)) = meminfo(line) {
            memory.set(key, value);
        } else if let Some(percent) = top_percent(line) {
            // The first line is since boot, which is not how busy the machine
            // is now; a single line leaves the CPU unknown rather than
            // reporting that average as the present.
            top_lines += 1;
            if top_lines == INTERVAL_SAMPLE {
                sample.cpu = Some(Cpu::Percent(percent));
            }
        } else if let Some(pressure) = pressure(line) {
            sample.memory = Memory::Pressure(pressure);
        }
    }
    if let Some(percent) = memory.percent() {
        sample.memory = Memory::Percent(percent);
    }
    if sample == Sample::default() {
        return Err(Error::Unreadable);
    }
    Ok(sample)
}

/// `cpu  483212 1201 183472 18473920 10922 0 4891 0 0 0`: the counters since
/// boot, of which `idle` and `iowait` are the time the machine had to spare.
fn counted(line: &str) -> Option<Cpu> {
    let mut words = line.split_whitespace();
    if words.next()? != "cpu" {
        return None;
    }
    let mut fields = [0u64; COUNTERS];
    let mut read = 0;
    for field in &mut fields {
        // An older kernel stops counting at steal.
        let Some(word) = words.next() else { break };
        *field = word.parse().ok()?;
        read += 1;
    }
    if read < COUNTERS_REQUIRED {
        return None;
    }
    // A hostile or broken host reports counter values that overflow the sum;
    // checked addition degrades the reading to unknown rather than wrapping
    // into a plausible percentage.
    let total: u64 = fields
        .iter()
        .try_fold(0u64, |sum, field| sum.checked_add(*field))?;
    let idle = fields[3].checked_add(fields[4])?;
    (total > 0).then(|| Cpu::Counted {
        busy: total.saturating_sub(idle),
        total,
    })
}

/// A `/proc/meminfo` line: `MemTotal:       32595824 kB` is the key and its
/// value in kB.
fn meminfo(line: &str) -> Option<(&str, u64)> {
    let (key, value) = line.split_once(':')?;
    Some((key, value.split_whitespace().next()?.parse().ok()?))
}

/// `kern.memorystatus_vm_pressure_level`: 1 normal, 2 warn, 4 critical. Any
/// other value is a level this app does not know, which says nothing about
/// pressure rather than saying there is none.
fn pressure(line: &str) -> Option<MemoryPressure> {
    match line.trim() {
        "1" => Some(MemoryPressure::Normal),
        "2" => Some(MemoryPressure::Warn),
        "4" => Some(MemoryPressure::Critical),
        _ => None,
    }
}

/// `CPU usage: 17.60% user, 14.3% sys, 68.36% idle`: the user and system time
/// are the work the machine did, which is what the rest of the app calls CPU
/// use.
fn top_percent(line: &str) -> Option<f32> {
    let mut fields = line.strip_prefix("CPU usage:")?.split(',');
    let user = percent_field(fields.next()?)?;
    let system = percent_field(fields.next()?)?;
    bounded(user + system)
}

/// `17.60% user` as the number its field opens with.
fn percent_field(field: &str) -> Option<f32> {
    field
        .split_whitespace()
        .next()?
        .trim_end_matches('%')
        .parse()
        .ok()
}

/// A percentage a host reported, clamped to what a percentage can be.
fn bounded(percent: f32) -> Option<f32> {
    (percent.is_finite() && (-PERCENT_SLACK..=100. + PERCENT_SLACK).contains(&percent))
        .then(|| percent.clamp(0., 100.))
}

/// The `/proc/meminfo` lines memory use needs, all in kB.
#[derive(Default)]
struct Meminfo {
    total: Option<u64>,
    available: Option<u64>,
    free: Option<u64>,
    buffers: Option<u64>,
    cached: Option<u64>,
}

impl Meminfo {
    fn set(&mut self, key: &str, value: u64) {
        let slot = match key {
            "MemTotal" => &mut self.total,
            "MemAvailable" => &mut self.available,
            "MemFree" => &mut self.free,
            "Buffers" => &mut self.buffers,
            "Cached" => &mut self.cached,
            _ => return,
        };
        *slot = Some(value);
    }

    /// Percent of memory in use. `MemAvailable` is the kernel's own estimate of
    /// what a new program could take; a kernel older than 3.14 has none, so its
    /// free, buffer, and cache pages stand in for it.
    fn percent(&self) -> Option<f32> {
        let total = self.total.filter(|total| *total > 0)?;
        let free = self.available.or_else(|| {
            let free = self.free?;
            free.checked_add(self.buffers?)?.checked_add(self.cached?)
        })?;
        // Memory in use beyond the total is a corrupt report, which says
        // nothing rather than reading as an idle machine.
        let used = total.checked_sub(free)?;
        bounded(used as f32 / total as f32 * 100.)
    }
}
