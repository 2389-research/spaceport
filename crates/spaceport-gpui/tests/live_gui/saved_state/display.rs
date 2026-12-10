// ABOUTME: Captures the named Spaceport process's visible window on the fixture's private display.
// ABOUTME: Keeps transient warning frames and reads their painted text after both widths are captured.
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

    pub(super) fn await_size(&self, isolated: &Isolated, window: &str, width: u32) {
        assert_eq!(self.window(isolated), window);
        let deadline = Instant::now() + TIMEOUT;
        let expected = format!("WIDTH={width}");
        loop {
            let mut command = isolated.sandbox.command("/usr/bin/xdotool", "capture.log");
            self.configure(&mut command);
            let (status, geometry) = run(
                &isolated.sandbox,
                command.args(["getwindowgeometry", "--shell", window]),
            );
            assert!(status.success(), "reading native window geometry failed");
            if geometry.lines().any(|line| line == expected)
                && geometry.lines().any(|line| line == "HEIGHT=600")
            {
                return;
            }
            assert!(
                Instant::now() < deadline,
                "expected {width}x600; got {geometry}"
            );
            thread::sleep(POLL);
        }
    }

    pub(super) fn capture(&self, test: &Qualification, window: &str, width: u32) -> Vec<PathBuf> {
        assert_eq!(self.window(&test.isolated), window);
        let sandbox = &test.isolated.sandbox;
        let mut frames = Vec::new();
        // OCR can outlast a flash. Take several frames through its entrance first.
        for index in 0..4 {
            let path = test
                .evidence
                .join(format!("repair-{width}-frame-{index}.png"));
            let mut capture = sandbox.command("/usr/bin/import", "capture.log");
            self.configure(&mut capture);
            let (status, _) = run(
                sandbox,
                capture.args(["-silent", "-window", window]).arg(&path),
            );
            assert!(status.success(), "native capture failed");
            assert_eq!(image::image_dimensions(&path).unwrap(), (width, 600));
            frames.push(path);
            thread::sleep(POLL);
        }
        assert_eq!(self.window(&test.isolated), window);
        frames
    }

    pub(super) fn best_frame(
        &self,
        test: &Qualification,
        width: u32,
        frames: &[PathBuf],
        score: impl Fn(&str) -> (bool, usize),
    ) -> bool {
        let mut best = None;
        for frame in frames {
            let mut read = test
                .isolated
                .sandbox
                .command("/usr/bin/tesseract", "ocr.log");
            self.configure(&mut read);
            let (status, text) = run(
                &test.isolated.sandbox,
                read.arg(frame).args(["stdout", "-l", "eng", "--psm", "11"]),
            );
            assert!(status.success(), "reading native warning text failed");
            let rank = score(&text);
            if best.is_none_or(|previous| rank >= previous) {
                fs::copy(frame, test.evidence.join(format!("repair-{width}.png"))).unwrap();
                test.record(&format!("repair-{width}-text.txt"), &text);
                best = Some(rank);
            }
        }
        best.unwrap().0
    }

    pub(super) fn stop(mut self, test: &Qualification) {
        let receipt = self.0.stop();
        test.record("display-exit.txt", receipt);
    }
}
