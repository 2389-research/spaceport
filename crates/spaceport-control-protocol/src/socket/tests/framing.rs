//! One JSON document per line, bounded both ways, whatever carries it.
use super::*;

#[test]
fn a_line_is_read_without_its_newline_and_nothing_after_it() {
    let line = read_line(&b"{\"a\":1}\nrest"[..]).unwrap();
    assert_eq!(line, b"{\"a\":1}");
}

#[test]
fn a_line_of_exactly_the_limit_is_read() {
    let mut bytes = vec![b'x'; MAX_MESSAGE];
    bytes.push(b'\n');
    assert_eq!(read_line(&bytes[..]).unwrap().len(), MAX_MESSAGE);
}

#[test]
fn a_line_over_the_limit_is_refused_without_reading_further() {
    // Endless input: the bound, not EOF, has to stop the read.
    let endless = io::repeat(b'x');
    assert!(matches!(
        read_line(endless),
        Err(crate::Error::MessageSize { limit }) if limit == MAX_MESSAGE
    ));
}

#[test]
fn a_peer_that_closes_early_leaves_what_it_sent() {
    // The caller then reports an empty line as no answer.
    assert_eq!(read_line(&b"partial"[..]).unwrap(), b"partial");
    assert!(read_line(&b""[..]).unwrap().is_empty());
}

#[test]
fn a_written_message_is_one_line_the_reader_takes_back() {
    let mut written = Vec::new();
    write_line(&mut written, &focus_request()).unwrap();
    assert_eq!(written.last(), Some(&b'\n'));
    assert_eq!(written.iter().filter(|&&byte| byte == b'\n').count(), 1);
    let request: Request = serde_json::from_slice(&read_line(&written[..]).unwrap()).unwrap();
    assert_eq!(request, focus_request());
}

#[test]
fn an_answer_must_leave_room_for_its_newline() {
    assert!(fits(&Response::Done {
        message: "n".into()
    }));
    let overhead = serde_json::to_vec(&Response::Done {
        message: String::new(),
    })
    .unwrap()
    .len();
    let text = |len| Response::Done {
        message: "n".repeat(len),
    };
    assert!(fits(&text(MAX_MESSAGE - overhead - 1)));
    assert!(!fits(&text(MAX_MESSAGE - overhead)));
}

struct SlowReader {
    bytes: &'static [u8],
    pos: usize,
    step: Duration,
    clock: std::rc::Rc<std::cell::Cell<Instant>>,
    timeouts: std::rc::Rc<std::cell::RefCell<Vec<Duration>>>,
}

impl Read for SlowReader {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        if self.pos >= self.bytes.len() || buf.is_empty() {
            return Ok(0);
        }
        buf[0] = self.bytes[self.pos];
        self.pos += 1;
        self.clock.set(self.clock.get() + self.step);
        Ok(1)
    }
}

impl TimedRead for SlowReader {
    fn set_read_timeout(&self, timeout: Duration) -> io::Result<()> {
        self.timeouts.borrow_mut().push(timeout);
        Ok(())
    }
}

#[test]
fn a_slow_client_dripping_bytes_times_out_at_the_total_deadline() {
    let start = Instant::now();
    let clock = std::rc::Rc::new(std::cell::Cell::new(start));
    let timeouts = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
    let reader = SlowReader {
        bytes: b"{\"a\":1}\n",
        pos: 0,
        step: Duration::from_millis(30),
        clock: clock.clone(),
        timeouts: timeouts.clone(),
    };
    let deadline = start + Duration::from_millis(80);
    let error = read_line_before(reader, deadline, || clock.get()).unwrap_err();
    assert!(
        matches!(&error, crate::Error::Io(source) if source.kind() == io::ErrorKind::TimedOut),
        "{error:?}"
    );
    assert_eq!(
        *timeouts.borrow(),
        vec![
            Duration::from_millis(80),
            Duration::from_millis(50),
            Duration::from_millis(20),
        ]
    );
}

#[test]
fn a_slow_client_that_finishes_before_the_total_deadline_succeeds() {
    let start = Instant::now();
    let clock = std::rc::Rc::new(std::cell::Cell::new(start));
    let timeouts = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
    let reader = SlowReader {
        bytes: b"ok\n",
        pos: 0,
        step: Duration::from_millis(20),
        clock: clock.clone(),
        timeouts: timeouts.clone(),
    };
    let deadline = start + Duration::from_millis(80);
    let line = read_line_before(reader, deadline, || clock.get()).unwrap();
    assert_eq!(line, b"ok");
    assert_eq!(
        *timeouts.borrow(),
        vec![
            Duration::from_millis(80),
            Duration::from_millis(60),
            Duration::from_millis(40),
        ]
    );
}

struct TimeoutErrorReader {
    bytes: &'static [u8],
    pos: usize,
    timeout_error: io::ErrorKind,
}

impl Read for TimeoutErrorReader {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let rest = &self.bytes[self.pos..];
        let count = rest.len().min(buf.len());
        buf[..count].copy_from_slice(&rest[..count]);
        self.pos += count;
        Ok(count)
    }
}

impl TimedRead for TimeoutErrorReader {
    fn set_read_timeout(&self, _timeout: Duration) -> io::Result<()> {
        Err(self.timeout_error.into())
    }
}

#[test]
fn invalid_input_from_set_read_timeout_still_reads_buffered_bytes() {
    let reader = TimeoutErrorReader {
        bytes: b"{\"ok\":true}\n",
        pos: 0,
        timeout_error: io::ErrorKind::InvalidInput,
    };
    let line = read_line(reader).unwrap();
    assert_eq!(line, b"{\"ok\":true}");

    let failing = TimeoutErrorReader {
        bytes: b"{\"ok\":true}\n",
        pos: 0,
        timeout_error: io::ErrorKind::PermissionDenied,
    };
    let error = read_line(failing).unwrap_err();
    assert!(
        matches!(&error, crate::Error::Io(source) if source.kind() == io::ErrorKind::PermissionDenied),
        "{error:?}"
    );
}
