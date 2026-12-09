//! The step read through this machine's own shell, as a local host is sampled:
//! the parsers see the real files and tools rather than a fixture.
use super::*;
use crate::host_load::{STEP_TIMEOUT, local_shell};

#[cfg(target_os = "linux")]
#[test]
fn this_machine_reports_its_cpu_and_memory() {
    let mut shell = local_shell().unwrap();
    let output = shell.run(COMMAND, STEP_TIMEOUT).unwrap();
    let sample = parse(&output.stdout).unwrap();
    assert!(sample.cpu.is_some());
    assert!(matches!(sample.memory, Memory::Percent(_)));
}

#[cfg(target_os = "macos")]
#[test]
fn this_machine_reports_its_cpu_and_pressure() {
    let mut shell = local_shell().unwrap();
    let output = shell.run(COMMAND, STEP_TIMEOUT).unwrap();
    let sample = parse(&output.stdout).unwrap();
    assert!(matches!(sample.cpu, Some(Cpu::Percent(_))));
    assert!(matches!(sample.memory, Memory::Pressure(_)));
}
