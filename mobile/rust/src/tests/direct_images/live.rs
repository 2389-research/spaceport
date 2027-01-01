// ABOUTME: Attaches to a disposable Herdr pane the way iOS does and scrolls an image.
// ABOUTME: Checks the image stays on its text row and the pane learns its pixel size.
use super::super::sandbox::{Sandbox, daemon_binary, stop_children};
use super::*;
use rustix::termios::Winsize;
use serde_json::{Value, json};
use spaceport_client::{ConnectTarget, connect};
use std::{
    fs::File,
    io::{BufRead, BufReader, Read, Write},
    os::unix::net::UnixStream,
    process::Child,
    sync::Mutex,
    time::{Duration, Instant},
};

const LIMIT: Duration = Duration::from_secs(15);

struct Children(Vec<Option<Child>>);

impl Drop for Children {
    fn drop(&mut self) {
        stop_children(&mut self.0);
    }
}

fn call(sandbox: &Sandbox, method: &str, params: Value) -> Value {
    let mut stream = UnixStream::connect(sandbox.dir.join("a.sock")).unwrap();
    stream.set_read_timeout(Some(LIMIT)).unwrap();
    writeln!(
        stream,
        "{}",
        json!({"id":"images", "method":method, "params":params})
    )
    .unwrap();
    let mut line = String::new();
    BufReader::new(stream).read_line(&mut line).unwrap();
    let mut reply: Value = serde_json::from_str(&line).unwrap();
    assert!(reply.get("result").is_some(), "{method}: {reply}");
    reply["result"].take()
}

fn until<T>(what: &str, mut read: impl FnMut() -> Option<T>) -> T {
    let deadline = Instant::now() + LIMIT;
    loop {
        if let Some(value) = read() {
            return value;
        }
        assert!(Instant::now() < deadline, "{what}");
        std::thread::yield_now();
    }
}

/// The row that shows `text` in the same projection the images come from.
fn row_of(session: &MobileSession, text: &str) -> Option<usize> {
    let terminal = session.poll(0)?.terminal?;
    terminal
        .cells
        .chunks(usize::from(terminal.width))
        .position(|row| {
            row.iter()
                .map(|cell| cell.symbol.as_str())
                .collect::<String>()
                .contains(text)
        })
}

#[test]
#[ignore = "requires an explicit HERDR_TEST_BINARY"]
fn an_attached_pane_scrolls_its_image_with_its_text() {
    let sandbox = Sandbox::new();
    let mut children = Children(vec![Some(
        sandbox
            .command(daemon_binary(), "daemon.log")
            .arg("server")
            .spawn()
            .unwrap(),
    )]);
    sandbox.wait_for_daemon(children.0[0].as_mut().unwrap(), LIMIT);
    let options = geometry(80, 24, 8, 16).unwrap();
    let client = connect(ConnectTarget::Socket(sandbox.socket()), options).unwrap();
    let session = MobileSession::from_client(
        client,
        Arc::new(Mutex::new(Projection::new(options))),
        None,
        Arc::default(),
        None,
    )
    .unwrap();
    let pane = until("focused pane", || session.poll(0)?.focused_pane);
    let terminal = call(&sandbox, "pane.get", json!({"pane_id":pane}));
    let size = Winsize {
        ws_col: 100,
        ws_row: 32,
        ws_xpixel: 2900,
        ws_ypixel: 2016,
    };
    let pty = rustix_openpty::openpty(None, Some(&size)).unwrap();
    children.0.push(Some(
        sandbox
            .command(daemon_binary(), "attach.log")
            .args([
                "terminal",
                "attach",
                terminal["pane"]["terminal_id"].as_str().unwrap(),
            ])
            .stdin(pty.user.try_clone().unwrap())
            .stdout(pty.user)
            .spawn()
            .unwrap(),
    ));
    let mut attached = File::from(pty.controller);
    let reader =
        std::thread::spawn(move || while attached.read(&mut [0; 4096]).is_ok_and(|n| n > 0) {});

    let pixels = "/wAA".repeat(256);
    std::fs::write(
        sandbox.dir.join("draw.sh"),
        format!(
            "until [ \"$(stty size)\" = '32 100' ]; do :; done\n\
             stty raw -echo min 0 time 20; printf '\\033[14t'\n\
             size=$(dd bs=1 count=14 2>/dev/null | tr -d '\\033'); stty sane\n\
             printf '\\033[2J\\033[26;1H\\033_Ga=T,f=24,s=16,v=16,i=7,c=100,r=3,C=1,q=2;{pixels}\\033\\\\ANCHOR %s\\n\\n\\n\\n' \"$size\"\n\
             while read -r line; do echo \"$line\"; done\n"
        ),
    )
    .unwrap();
    let send = |text: &str| {
        call(
            &sandbox,
            "pane.send_input",
            json!({"pane_id":pane, "text":text, "keys":["enter"]}),
        )
    };
    // The first grid ends above the image. Herdr also keeps a scrollbar column inside it.
    let boot = session.poll(0).unwrap().boot_id;
    session.fit_attached_pane(boot, 103, 34, 29, 63).unwrap();
    send("sh draw.sh");
    until("pixel size reached the pane", || {
        row_of(&session, "ANCHOR [4;2016;2900t")
    });
    let mut version = 0;
    let mut rows = Vec::new();
    for step in 0..8 {
        let scene = until("current image", || {
            let scene = session.wait_terminal_images(pane.clone(), version)?;
            (scene.placements.len() == 1).then_some(scene)
        });
        version = scene.version;
        let image = &scene.placements[0];
        assert_eq!((image.x, image.width, image.height), (0., 100., 3.));
        assert_eq!((image.crop_width, image.crop_height), (1., 1.));
        assert_eq!(
            session.terminal_image(image.serial).unwrap().data.len(),
            768
        );
        rows.push(image.y);
        send(&format!("line {step}"));
        until("echoed line", || row_of(&session, &format!("line {step}")));
        until("image on its text row", || {
            let anchor = row_of(&session, "ANCHOR")? as f64;
            let scene = session.wait_terminal_images(pane.clone(), 0)?;
            (scene.placements.first()?.y == anchor).then_some(())
        });
    }
    assert!(
        rows.first() > rows.last(),
        "the image never scrolled: {rows:?}"
    );
    session.disconnect();
    drop(children);
    reader.join().unwrap();
}
