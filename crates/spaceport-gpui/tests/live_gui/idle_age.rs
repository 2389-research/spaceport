// ABOUTME: Captures the daemon-free native sidebar at three widths on an owned display.
// ABOUTME: Waits on the fixture's own lines, so each frame is the width it names.
use super::*;
use crate::display_server::DisplayServer;
use rustix::process::{Pid, Signal, kill_process};
use std::{
    io::{BufRead as _, BufReader},
    path::PathBuf,
    process::Stdio,
    sync::mpsc,
};

/// A bound on a run that is already failing, never a delay to settle for.
const TIMEOUT: Duration = Duration::from_secs(60);
/// How long one channel receive waits before the deadline is checked again.
const POLL: Duration = Duration::from_millis(100);
/// The fixture's stderr tails kept for the failure message.
const KEPT_LINES: usize = 60;
/// The sidebar widths captured: the default, a narrow strip, and the narrowest
/// the sidebar takes. The narrow ones are where an idle age has to give up
/// room, so they are the reason this runs at three sizes.
const WIDTHS: [u32; 3] = [232, 200, 160];
/// The room the fixture leaves for the terminal beside the sidebar; it computes
/// the same window width from the sidebar width this asks for.
const TERMINAL_ROOM: u32 = 480;

#[test]
#[ignore = "requires the private Linux desktop and its X11 capture tools; no daemon"]
fn native_idle_age_capture() {
    let evidence = PathBuf::from(
        std::env::var_os("SPACEPORT_IDLE_AGE_EVIDENCE")
            .expect("set SPACEPORT_IDLE_AGE_EVIDENCE to an absolute directory"),
    );
    assert!(
        evidence.is_absolute(),
        "the idle-age evidence directory must be absolute"
    );
    fs::create_dir_all(evidence.join("sync")).unwrap();
    let frames = WIDTHS.map(|width| capture_width(&evidence, width));
    // Three sizes of one scene: a blank capture, or a width the fixture never
    // applied, leaves two of these frames identical.
    for (left, right) in [(0, 1), (1, 2), (0, 2)] {
        assert_ne!(
            fs::read(&frames[left]).unwrap(),
            fs::read(&frames[right]).unwrap(),
            "the {} px and {} px runs captured the same frame",
            WIDTHS[left],
            WIDTHS[right]
        );
    }
    fs::write(
        evidence.join("complete.txt"),
        format!("captured the seeded sidebar at {WIDTHS:?} px\n"),
    )
    .unwrap();
    eprintln!("IDLE AGE capture: {} frames in {evidence:?}", WIDTHS.len());
}

/// Runs the fixture once at `width` and returns the frame it captured.
fn capture_width(evidence: &Path, width: u32) -> PathBuf {
    let isolated = Isolated {
        sandbox: Sandbox::new(),
        daemon: None,
        gui: None,
    };
    let mut display = DisplayServer::spawn(&isolated.sandbox);
    display.require_x11("capture idle ages");
    await_display(&mut display);
    assert!(std::env::var_os("SPACEPORT_TEST_GUI").is_none());
    let mut command = gui_command(&isolated.sandbox, |_| None);
    display.configure(&mut command);
    command
        .env("HERDR_TEST_IDLE_AGE", "1")
        .env("HERDR_TEST_IDLE_AGE_WIDTH", width.to_string())
        .env("HERDR_TEST_IDLE_AGE_DIR", evidence.join("sync"))
        .arg("--sidebar-test");
    let mut native = Native::spawn(command);
    native.await_line(&format!("idle-age {width} ready"));

    let sandbox = &isolated.sandbox;
    let window = window_id(sandbox, &display, native.child.id());
    let (status, geometry) = tool(
        sandbox,
        &display,
        "/usr/bin/xdotool",
        &["getwindowgeometry", "--shell", &window],
    );
    assert!(
        status.success(),
        "reading the fixture window failed: {geometry}"
    );
    fs::write(evidence.join(format!("geometry-{width}.txt")), &geometry).unwrap();
    let expected_width = width + TERMINAL_ROOM;
    assert_eq!(
        geometry_value(&geometry, "WIDTH"),
        Some(expected_width),
        "the {width} px sidebar did not fill a {expected_width} px window: {geometry}"
    );
    let height = geometry_value(&geometry, "HEIGHT")
        .unwrap_or_else(|| panic!("no window height in {geometry:?}"));

    let frame = evidence.join(format!("sidebar-{width}.png"));
    let target = frame.to_str().expect("the evidence path is UTF-8");
    let (status, _) = tool(
        sandbox,
        &display,
        "/usr/bin/import",
        &["-silent", "-window", &window, target],
    );
    assert!(status.success(), "capturing the {width} px sidebar failed");
    assert!(
        fs::metadata(&frame).unwrap().len() > 0,
        "the {width} px capture is empty"
    );
    assert_eq!(
        image::image_dimensions(&frame).unwrap(),
        (expected_width, height),
        "the {width} px capture is not the fixture's window"
    );

    fs::write(evidence.join("sync").join(format!("{width}.stop")), b"").unwrap();
    let (status, log) = native.finish();
    assert!(
        status.success(),
        "the {width} px fixture failed: {status}\n{}",
        log.join("\n")
    );
    assert!(
        log.iter()
            .any(|line| line.contains("IDLE AGE native PASS:")),
        "the {width} px fixture reported no verdict:\n{}",
        log.join("\n")
    );
    fs::write(
        evidence.join(format!("fixture-{width}.log")),
        log.join("\n"),
    )
    .unwrap();
    let receipt = display.stop();
    fs::write(evidence.join(format!("display-{width}-exit.txt")), receipt).unwrap();
    frame
}

/// Waits for the private Xvfb to publish its display number.
///
/// The server writes that number into a file this process can only re-read, so
/// the wait retries the read and ends on the write itself; the deadline is
/// there to fail a server that never starts.
fn await_display(server: &mut DisplayServer) {
    let deadline = Instant::now() + TIMEOUT;
    while server.published().is_none() {
        assert!(
            Instant::now() < deadline,
            "the private display server never published a display"
        );
        std::hint::spin_loop();
    }
}

/// The fixture's window once the private display lists it.
fn window_id(sandbox: &Sandbox, display: &DisplayServer, pid: u32) -> String {
    let deadline = Instant::now() + TIMEOUT;
    loop {
        let (_, output) = tool(
            sandbox,
            display,
            "/usr/bin/xdotool",
            &["search", "--onlyvisible", "--pid", &pid.to_string()],
        );
        if let Ok(id) = output.trim().parse::<u32>() {
            return format!("0x{id:x}");
        }
        assert!(
            Instant::now() < deadline,
            "xdotool listed no window for the fixture: {output:?}"
        );
        std::hint::spin_loop();
    }
}

/// One `xdotool getwindowgeometry --shell` field.
fn geometry_value(geometry: &str, field: &str) -> Option<u32> {
    let prefix = format!("{field}=");
    geometry
        .lines()
        .find_map(|line| line.strip_prefix(prefix.as_str()))
        .and_then(|value| value.parse().ok())
}

/// Runs one X11 tool against the fixture's own display and returns its exit and
/// standard output, bounded so a stuck tool fails the run instead of leaving a
/// child behind.
fn tool(
    sandbox: &Sandbox,
    display: &DisplayServer,
    program: &str,
    args: &[&str],
) -> (ExitStatus, String) {
    let mut command = sandbox.command(program, "capture.log");
    display.configure(&mut command);
    command.args(args).stdout(Stdio::piped());
    let child = command
        .spawn()
        .unwrap_or_else(|error| panic!("could not start {program}: {error}"));
    let pid = Pid::from_raw(child.id() as i32);
    let (sender, receiver) = mpsc::channel();
    std::thread::spawn(move || {
        let _ = sender.send(child.wait_with_output());
    });
    match receiver.recv_timeout(TIMEOUT) {
        Ok(Ok(output)) => (
            output.status,
            String::from_utf8_lossy(&output.stdout).into_owned(),
        ),
        Ok(Err(error)) => panic!("waiting for {program} failed: {error}"),
        Err(mpsc::RecvTimeoutError::Disconnected) => panic!("{program} reported no exit"),
        Err(mpsc::RecvTimeoutError::Timeout) => {
            if let Some(pid) = pid {
                let _ = kill_process(pid, Signal::KILL);
            }
            panic!("timed out waiting for {program} {args:?}");
        }
    }
}

/// The native fixture, whose stderr the test reads line by line: its own
/// readiness and verdict arrive as lines, so nothing here waits on a clock for
/// the window to settle.
struct Native {
    child: Child,
    lines: mpsc::Receiver<String>,
    kept: Vec<String>,
}

impl Native {
    fn spawn(mut command: Command) -> Self {
        command.stderr(Stdio::piped());
        let mut child = command
            .spawn()
            .expect("the native fixture binary did not start");
        let stderr = child.stderr.take().expect("the fixture's stderr is piped");
        let (sender, lines) = mpsc::channel();
        std::thread::spawn(move || {
            for line in BufReader::new(stderr).lines() {
                let Ok(line) = line else { break };
                if sender.send(line).is_err() {
                    break;
                }
            }
        });
        Self {
            child,
            lines,
            kept: Vec::new(),
        }
    }

    /// Keeps the lines read so far, bounded, for a failure message.
    fn keep(&mut self, line: String) {
        if self.kept.len() == KEPT_LINES {
            self.kept.remove(0);
        }
        self.kept.push(line);
    }

    /// Reads until the fixture prints `marker`.
    fn await_line(&mut self, marker: &str) {
        let deadline = Instant::now() + TIMEOUT;
        loop {
            let received = self.lines.recv_timeout(POLL);
            match received {
                Ok(line) => {
                    self.keep(line);
                    if self.kept.last().is_some_and(|line| line.contains(marker)) {
                        return;
                    }
                }
                Err(mpsc::RecvTimeoutError::Disconnected) => panic!(
                    "the fixture exited before it reported {marker:?}:\n{}",
                    self.kept.join("\n")
                ),
                Err(mpsc::RecvTimeoutError::Timeout) => assert!(
                    Instant::now() < deadline,
                    "the fixture never reported {marker:?}:\n{}",
                    self.kept.join("\n")
                ),
            }
        }
    }

    /// Reads the rest of the fixture's output and reaps it.
    fn finish(mut self) -> (ExitStatus, Vec<String>) {
        let deadline = Instant::now() + TIMEOUT;
        loop {
            let received = self.lines.recv_timeout(POLL);
            match received {
                Ok(line) => self.keep(line),
                Err(mpsc::RecvTimeoutError::Disconnected) => break,
                Err(mpsc::RecvTimeoutError::Timeout) => assert!(
                    Instant::now() < deadline,
                    "the fixture did not exit:\n{}",
                    self.kept.join("\n")
                ),
            }
        }
        let status = self.child.wait().expect("reaping the native fixture");
        (status, std::mem::take(&mut self.kept))
    }
}

impl Drop for Native {
    fn drop(&mut self) {
        if self.child.try_wait().is_ok_and(|status| status.is_none()) {
            let _ = self.child.kill();
            let _ = self.child.wait();
        }
    }
}
