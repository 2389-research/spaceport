//! How a host's load reads in its sidebar row, and how hot a number has to be
//! before the row colours.

use super::{Load, Memory, MemoryPressure};
use crate::config::Theme;
use gpui::SharedString;

/// Where a percentage turns yellow, then red: the levels at which a machine
/// starts to slow the work running on it.
const WARN_PERCENT: f32 = 70.;
const CRITICAL_PERCENT: f32 = 90.;

/// One host's load as its sidebar row shows it.
pub(crate) struct Summary {
    /// `CPU 12% · MEM 34%`, or `CPU 12% · MEM warn` on macOS.
    pub text: SharedString,
    /// The colour of the hottest part, so the row turns as the machine does.
    pub color: u32,
}

/// The reading `load` shows, or None while the host has reported nothing: a
/// host that has not said is left out, not shown idle.
pub(crate) fn summary(load: &Load, theme: &Theme) -> Option<Summary> {
    let mut parts: Vec<String> = Vec::new();
    let mut heat = Heat::Cool;
    if let Some(cpu) = load.cpu {
        parts.push(format!("CPU {cpu:.0}%"));
        heat = heat.max(Heat::of(cpu));
    }
    match load.memory {
        Memory::Percent(percent) => {
            parts.push(format!("MEM {percent:.0}%"));
            heat = heat.max(Heat::of(percent));
        }
        Memory::Pressure(pressure) => {
            parts.push(format!("MEM {}", pressure_word(pressure)));
            heat = heat.max(Heat::of_pressure(pressure));
        }
        Memory::Unavailable => {}
    }
    if parts.is_empty() {
        return None;
    }
    let color = match heat {
        Heat::Cool => theme.muted,
        Heat::Warm => theme.ink(theme.palette[3]),
        Heat::Hot => theme.ink(theme.palette[1]),
    };
    Some(Summary {
        text: SharedString::from(parts.join(" · ")),
        color,
    })
}

/// How much a number asks the reader to look.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Heat {
    Cool,
    Warm,
    Hot,
}

impl Heat {
    fn of(percent: f32) -> Self {
        if percent >= CRITICAL_PERCENT {
            Self::Hot
        } else if percent >= WARN_PERCENT {
            Self::Warm
        } else {
            Self::Cool
        }
    }

    /// A pressure level is already a judgment about the machine.
    fn of_pressure(pressure: MemoryPressure) -> Self {
        match pressure {
            MemoryPressure::Normal => Self::Cool,
            MemoryPressure::Warn => Self::Warm,
            MemoryPressure::Critical => Self::Hot,
        }
    }
}

/// macOS's own name for the pressure level it reported.
pub(crate) fn pressure_word(pressure: MemoryPressure) -> &'static str {
    match pressure {
        MemoryPressure::Normal => "normal",
        MemoryPressure::Warn => "warn",
        MemoryPressure::Critical => "critical",
    }
}
