use super::*;

fn connected(targets: &[&str]) -> Vec<(String, String)> {
    targets
        .iter()
        .map(|target| (format!("label-{target}"), (*target).to_owned()))
        .collect()
}

fn history(enabled: bool) -> anyhow::Result<RemotePaneHistory> {
    Ok(RemotePaneHistory::parse_text(Some(format!(
        "[experimental]\npane_history = {enabled}\n"
    )))?)
}

#[test]
fn failures_show_their_ssh_cause_once() {
    let error: crate::Error =
        crate::herdr_settings::Error::Remote(spaceport_client::Error::ScriptTimeout).into();
    assert_eq!(
        describe(&error),
        "could not reach the host's Herdr config: host script made no progress before its deadline"
    );
}

#[test]
fn sync_loads_new_hosts_once_and_drops_disconnected_ones() {
    let mut remote = RemoteHistory::default();
    let jobs = remote.sync(connected(&["a", "b", "a"]), false);
    assert_eq!(
        jobs.iter()
            .map(|job| job.target.as_str())
            .collect::<Vec<_>>(),
        ["a", "b"]
    );
    assert!(remote.sync(connected(&["a", "b"]), false).is_empty());

    let dropped = jobs[1].cancel.clone();
    assert!(remote.sync(connected(&["a"]), false).is_empty());
    assert!(
        dropped.load(Ordering::Acquire),
        "a disconnected host stops its SSH command"
    );
    assert!(!jobs[0].cancel.load(Ordering::Acquire));
    assert_eq!(remote.hosts().len(), 1);
}

#[test]
fn late_results_cannot_overwrite_a_newer_read() -> anyhow::Result<()> {
    let mut remote = RemoteHistory::default();
    let first = remote.sync(connected(&["a"]), false).remove(0);
    let second = remote.sync(connected(&["a"]), true).remove(0);
    assert!(first.cancel.load(Ordering::Acquire));
    assert_eq!(second.target, "a");
    assert!(!remote.finish("a", first.generation, Ok(history(true)?)));
    assert!(matches!(remote.hosts()[0].state, HostState::Loading));
    assert!(remote.finish("a", second.generation, Ok(history(false)?)));
    assert!(matches!(
        &remote.hosts()[0].state,
        HostState::Ready(history) if !history.enabled
    ));
    Ok(())
}

#[test]
fn a_reload_rereads_every_kept_host() -> anyhow::Result<()> {
    let mut remote = RemoteHistory::default();
    let load = remote.sync(connected(&["a"]), false).remove(0);
    assert!(remote.finish("a", load.generation, Ok(history(true)?)));
    // Without a reload a host already listed is kept as it is.
    assert!(remote.sync(connected(&["a"]), false).is_empty());
    assert!(matches!(
        &remote.hosts()[0].state,
        HostState::Ready(history) if history.enabled
    ));
    // A reload reads it again, and its earlier answer no longer applies.
    let reread = remote.sync(connected(&["a"]), true).remove(0);
    assert!(
        load.cancel.load(Ordering::Acquire),
        "the replaced read is cancelled"
    );
    assert!(
        !remote.finish("a", load.generation, Ok(history(false)?)),
        "a late answer cannot replace the newer read"
    );
    assert!(matches!(remote.hosts()[0].state, HostState::Loading));
    assert!(remote.finish("a", reread.generation, Ok(history(false)?)));
    assert!(matches!(
        &remote.hosts()[0].state,
        HostState::Ready(history) if !history.enabled
    ));
    Ok(())
}
