use super::*;

/// The until-variant is the general wait and the older signature delegates to
/// it; both refuse a target that is really an option before the shared registry
/// is touched, so no dial leaves the process here.
#[test]
fn shared_waits_reject_an_option_target_before_any_dial() {
    let plain = shared_script_command("-oProxyCommand=bad", "true", mux::Lane::Quick).err();
    let until = shared_script_command_until(
        "-oProxyCommand=bad",
        "true",
        mux::Lane::Quick,
        Instant::now(),
        || true,
    )
    .err();
    for error in [plain, until] {
        assert!(matches!(
            error,
            Some(crate::Error::Ssh(Error::InvalidTarget))
        ));
    }
}
