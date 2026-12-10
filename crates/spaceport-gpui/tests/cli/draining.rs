// ABOUTME: Fills a child's stdout and stderr past their pipe buffers, so the shared wait must drain both.
// ABOUTME: The child is this test binary re-executed, so no shell, script or extra binary is involved.
use super::*;
use std::io::Write;

/// The one test the child runs, and the name it is filtered to.
const FIXTURE_TEST: &str = "draining::a_command_that_fills_both_pipes_is_read_to_the_end";
/// Set by the spawn below; with `FIXTURE_TEST` on the command line it turns
/// this test into its own fixture.
const FIXTURE: &str = "SPACEPORT_CLI_PIPE_FIXTURE";
/// One block is Linux's default pipe capacity and four times macOS's, so the
/// four blocks per pipe are what exceed every capacity this runs on.
const BLOCK: usize = 64 * 1024;
const BLOCKS: usize = 4;
/// The fixture writes and exits at once; this only fails a stuck child.
const FIXTURE_LIMIT: Duration = Duration::from_secs(60);

/// The fixture child of the test below: it fills both pipes and exits. Run
/// under any other name it is the test that starts it.
#[test]
fn a_command_that_fills_both_pipes_is_read_to_the_end() {
    // Both of these come from the spawn below. The variable alone could be
    // inherited from the environment around this test, which would then fill
    // its own pipes and pass without proving anything.
    let fixture = std::env::var_os(FIXTURE).is_some()
        && std::env::args().any(|argument| argument == FIXTURE_TEST);
    if fixture {
        let block = vec![b'x'; BLOCK];
        for _ in 0..BLOCKS {
            std::io::stdout().write_all(&block).unwrap();
            std::io::stderr().write_all(&block).unwrap();
        }
        std::io::stdout().flush().unwrap();
        std::io::stderr().flush().unwrap();
        return;
    }
    assert!(
        std::env::var_os(FIXTURE).is_none(),
        "{FIXTURE} is set in this test's environment, so the run would fill \
         its own pipes instead of the child's"
    );
    // --nocapture is what puts the child's writes on the real pipes instead of
    // libtest's capture buffer, where they would never fill one.
    let child = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", FIXTURE_TEST, "--nocapture"])
        .env(FIXTURE, "1")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let output = wait(child, &["the pipe fixture"], FIXTURE_LIMIT);
    assert!(output.status.success(), "{}", output.status);
    for (name, bytes) in [("stdout", &output.stdout), ("stderr", &output.stderr)] {
        // libtest's own lines reach the same stdout, so the fixture's bytes are
        // the longest unbroken run rather than the whole pipe.
        assert_eq!(
            longest_run(bytes, b'x'),
            BLOCK * BLOCKS,
            "the child's {name} carried {} bytes",
            bytes.len()
        );
    }
}

/// The longest unbroken run of `byte` in `bytes`.
fn longest_run(bytes: &[u8], byte: u8) -> usize {
    let mut longest = 0;
    let mut run = 0;
    for current in bytes {
        if *current == byte {
            run += 1;
            longest = longest.max(run);
        } else {
            run = 0;
        }
    }
    longest
}
