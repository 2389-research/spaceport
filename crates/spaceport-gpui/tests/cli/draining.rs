// ABOUTME: Fills a child's stdout and stderr past their pipe buffers, so the shared wait must drain both.
// ABOUTME: The child is this test binary re-executed, so no shell, script or extra binary is involved.
use super::*;
use std::io::Write;

/// Set in the re-executed child; its presence turns this test into its fixture.
const FIXTURE: &str = "SPACEPORT_CLI_PIPE_FIXTURE";
/// A block larger than any pipe this runs on holds: 64 KiB on Linux, 16 KiB on
/// macOS, and less on Windows. Four of them on each pipe cannot fit.
const BLOCK: usize = 64 * 1024;
const BLOCKS: usize = 4;
/// The fixture writes and exits at once; this only fails a stuck child.
const FIXTURE_LIMIT: Duration = Duration::from_secs(60);

/// The fixture child of the test below. Run without the variable it is the
/// test that starts it, so the child's test set is exactly this one name.
#[test]
fn a_command_that_fills_both_pipes_is_read_to_the_end() {
    if std::env::var_os(FIXTURE).is_some() {
        let block = vec![b'x'; BLOCK];
        for _ in 0..BLOCKS {
            std::io::stdout().write_all(&block).unwrap();
            std::io::stderr().write_all(&block).unwrap();
        }
        std::io::stdout().flush().unwrap();
        std::io::stderr().flush().unwrap();
        return;
    }
    // --nocapture is what puts the child's writes on the real pipes instead of
    // libtest's capture buffer, where they would never fill one.
    let child = Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "draining::a_command_that_fills_both_pipes_is_read_to_the_end",
            "--nocapture",
        ])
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
