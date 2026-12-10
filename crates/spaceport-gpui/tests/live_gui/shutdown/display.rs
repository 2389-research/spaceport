// ABOUTME: Captures the named Spaceport process's visible window on the fixture's private display.
// ABOUTME: Checks actual PNG dimensions and reads card text from painted pixels.
use super::*;
use crate::display_server::DisplayServer;

pub(super) struct Display(DisplayServer);

impl Display {
    pub(super) fn start(sandbox: &Sandbox) -> Self {
        let mut server = DisplayServer::spawn(sandbox);
        let deadline = Instant::now() + TIMEOUT;
        while server.published().is_none() {
            assert!(
                Instant::now() < deadline,
                "the private display server did not publish its address"
            );
            thread::sleep(POLL);
        }
        Self(server)
    }

    pub(super) fn configure(&self, command: &mut Command) {
        self.0.configure(command);
    }

    pub(super) fn window(&self, isolated: &Isolated) -> String {
        self.0.require_x11("find the GUI's window");
        let mut command = isolated.sandbox.command("/usr/bin/xdotool", "capture.log");
        self.configure(&mut command);
        let (status, output) = run(
            &isolated.sandbox,
            command.args([
                "search",
                "--onlyvisible",
                "--pid",
                &isolated.gui.as_ref().unwrap().id().to_string(),
            ]),
        );
        assert!(status.success(), "no native window for the owned GUI");
        let id = output
            .trim()
            .parse::<u32>()
            .expect("expected one visible X window for the GUI PID");
        format!("0x{id:x}")
    }

    pub(super) fn capture(
        &self,
        test: &Qualification,
        window: &str,
        label: &str,
        width: u32,
        stopped: bool,
    ) -> bool {
        assert_eq!(self.window(&test.isolated), window);
        let sandbox = &test.isolated.sandbox;
        let path = test.evidence.join(format!("{label}.png"));
        let deadline = Instant::now() + TIMEOUT;
        loop {
            let mut capture = sandbox.command("/usr/bin/import", "capture.log");
            self.configure(&mut capture);
            let (status, _) = run(
                sandbox,
                capture.args(["-silent", "-window", window]).arg(&path),
            );
            assert!(status.success(), "native capture failed");
            let size = image::image_dimensions(&path).unwrap();
            // A resize or reconnect can be acknowledged before the window repaints.
            if size == (width, 600) {
                let mut read = sandbox.command("/usr/bin/tesseract", "ocr.log");
                self.configure(&mut read);
                let (status, text) = run(
                    sandbox,
                    read.arg(&path).args(["stdout", "-l", "eng", "--psm", "11"]),
                );
                assert!(status.success(), "reading native card text failed");
                test.record(&format!("{label}-text.txt"), &text);
                let text = text
                    .split_whitespace()
                    .collect::<Vec<_>>()
                    .join(" ")
                    .to_lowercase();
                let title = text.contains("herdr stopped");
                let action = text.contains("start herdr");
                let painted = (stopped && title && action)
                    || (!stopped
                        && text.contains(&REPLACEMENT_PROMPT.to_lowercase())
                        && !title
                        && !action
                        && !text.contains("reconnect now")
                        && !text.contains("reconnecting to"));
                if painted || Instant::now() >= deadline {
                    assert!(!text.is_empty(), "{label}: OCR returned no visible text");
                    assert_eq!(self.window(&test.isolated), window);
                    test.record(
                        &format!("{label}-window.txt"),
                        format!("XID {window}, {width}x600\n"),
                    );
                    return painted;
                }
            } else {
                assert!(
                    Instant::now() < deadline,
                    "{label}: expected native dimensions {width}x600; captured {size:?}"
                );
            }
            thread::sleep(POLL);
        }
    }
}
