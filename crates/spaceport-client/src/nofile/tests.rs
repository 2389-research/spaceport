use super::*;

fn limit(current: Option<u64>, maximum: Option<u64>) -> Rlimit {
    Rlimit { current, maximum }
}

#[test]
fn a_soft_limit_below_the_target_rises_to_it() {
    assert_eq!(
        raised(limit(Some(256), Some(65_535))),
        Some(limit(Some(TARGET), Some(65_535))),
    );
}

#[test]
fn a_hard_limit_below_the_target_is_the_ceiling() {
    assert_eq!(
        raised(limit(Some(256), Some(1_024))),
        Some(limit(Some(1_024), Some(1_024))),
    );
}

#[test]
fn an_infinite_hard_limit_still_rises() {
    assert_eq!(
        raised(limit(Some(256), None)),
        Some(limit(Some(TARGET), None)),
    );
}

#[test]
fn a_limit_that_already_reaches_the_target_is_left_alone() {
    assert_eq!(raised(limit(Some(TARGET), None)), None);
    // A box that allows more keeps it: the soft limit never falls.
    assert_eq!(raised(limit(Some(TARGET * 2), Some(TARGET * 4))), None);
    // An infinite soft limit covers every target.
    assert_eq!(raised(limit(None, None)), None);
    assert_eq!(raised(limit(None, Some(1_024))), None);
}

#[test]
fn raising_keeps_the_hard_limit_and_settles() {
    let before = getrlimit(Resource::Nofile);
    raise();
    let after = getrlimit(Resource::Nofile);
    assert_eq!(after.maximum, before.maximum);
    match (before.current, after.current) {
        (None, None) => {}
        (Some(before), Some(after)) => assert!(after >= before),
        (before, after) => panic!("the soft limit changed shape: {before:?} to {after:?}"),
    }
    // A second call, as a restarted process would make, changes nothing.
    raise();
    assert_eq!(getrlimit(Resource::Nofile), after);
}
