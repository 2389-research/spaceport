// ABOUTME: Prove this machine's answers about a preset's directory and agent.
// ABOUTME: Cover a missing path, a file where a directory belongs, and both agent rules.
use super::*;
use std::os::unix::fs::PermissionsExt;

fn state() -> anyhow::Result<tempfile::TempDir> {
    Ok(tempfile::Builder::new().prefix("rex-local").tempdir()?)
}

fn runnable(path: &Path, mode: u32) -> anyhow::Result<()> {
    fs::write(path, b"#!/bin/sh\n")?;
    fs::set_permissions(path, fs::Permissions::from_mode(mode))?;
    Ok(())
}

#[test]
fn a_directory_a_file_and_no_path_read_apart() -> anyhow::Result<()> {
    let temp = state()?;
    let dir = temp.path().join("project");
    fs::create_dir(&dir)?;
    let file = temp.path().join("notes");
    runnable(&file, 0o600)?;
    let machine = Machine::here();

    assert_eq!(
        machine.directory(&dir.to_string_lossy()),
        Located::Directory
    );
    assert_eq!(machine.directory(&file.to_string_lossy()), Located::File);
    assert_eq!(
        machine.directory(&temp.path().join("gone").to_string_lossy()),
        Located::Missing
    );
    Ok(())
}

#[test]
fn an_agent_path_is_that_executable() -> anyhow::Result<()> {
    let temp = state()?;
    let agent = temp.path().join("claude");
    runnable(&agent, 0o755)?;
    let machine = Machine::here();
    assert!(machine.agent(&agent.to_string_lossy()));

    let plain = temp.path().join("notes");
    runnable(&plain, 0o644)?;
    assert!(!machine.agent(&plain.to_string_lossy()), "not executable");
    assert!(
        !machine.agent(&temp.path().to_string_lossy()),
        "a directory is not an agent"
    );
    Ok(())
}

#[test]
fn a_bare_agent_name_is_found_one_path_entry_at_a_time() -> anyhow::Result<()> {
    let temp = state()?;
    let empty = temp.path().join("empty");
    fs::create_dir(&empty)?;
    let found = temp.path().join("bin");
    fs::create_dir(&found)?;
    runnable(&found.join("claude"), 0o755)?;
    let elsewhere = temp.path().join("plain");
    fs::create_dir(&elsewhere)?;
    runnable(&elsewhere.join("claude"), 0o644)?;

    assert!(!on_path("claude", empty.as_os_str()));
    assert!(on_path("claude", found.as_os_str()));
    assert!(!on_path("claude", elsewhere.as_os_str()));
    let both = env::join_paths([empty.as_os_str(), found.as_os_str()]).unwrap();
    assert!(on_path("claude", &both), "a later entry still counts");
    Ok(())
}

#[test]
fn an_agent_name_on_no_path_entry_is_not_found() {
    assert!(!Machine::here().agent("spaceport-no-such-agent-1628"));
}

#[test]
fn a_directory_this_process_cannot_look_into_is_unreadable_not_missing() -> anyhow::Result<()> {
    let temp = state()?;
    let closed = temp.path().join("closed");
    let child = closed.join("project");
    fs::create_dir_all(&child)?;
    fs::set_permissions(&closed, fs::Permissions::from_mode(0o000))?;
    let looked = Machine::here().directory(&child.to_string_lossy());
    // Restore before the temporary directory is removed, whatever the answer.
    fs::set_permissions(&closed, fs::Permissions::from_mode(0o700))?;
    assert_eq!(looked, Located::Unreadable);
    Ok(())
}

#[test]
fn an_execute_bit_for_another_class_does_not_make_a_file_runnable() -> anyhow::Result<()> {
    let temp = state()?;
    let machine = Machine::here();
    // Only "everyone else" may run it: its owner (this process's user) may not.
    let other = temp.path().join("other-only");
    runnable(&other, 0o001)?;
    assert!(
        !machine.agent(&other.to_string_lossy()),
        "an owner does not run a file whose only execute bit is another class's"
    );
    // Only its owner may run it: this process is the owner.
    let owner = temp.path().join("owner-only");
    runnable(&owner, 0o100)?;
    assert!(machine.agent(&owner.to_string_lossy()));
    Ok(())
}
