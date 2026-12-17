// ABOUTME: Checks a test that needs a master is not at the mercy of a machine
// ABOUTME: that lost its first login: the next one runs instead of backing off.
use super::*;

/// The first dial exits before its socket appears, as a login a busy machine
/// loses does; every dial after it answers.
const LOST_ONCE: &str = r#"flag="${pid%/*}/lost-once"
if [ ! -e "$flag" ]; then
    : > "$flag"
    exit 1
fi
echo $$ > "$pid"
: > "$socket"
exec sleep 30"#;

#[test]
fn a_login_the_machine_lost_is_run_again_instead_of_waiting_out_its_backoff() {
    let (registry, fixture) = fake("lost-login", LOST_ONCE);
    let channel = master(&registry, Lane::Quick);
    assert!(channel.socket.exists());
    assert_eq!(fixture.starts(), 2);
}
