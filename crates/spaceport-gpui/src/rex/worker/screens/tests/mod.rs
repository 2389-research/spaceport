// ABOUTME: Reject stale tab requests between reads and contain partial exports.
// ABOUTME: Keep a failed screen independent of unrelated panes on the channel.
use super::*;

/// A channel that answers in place of Rex, so a batch can be driven without a
/// server: what each read answers, and how many reads it took.
#[derive(Default)]
struct Fake {
    /// What every frame read answers: a partial export, or a lost connection.
    frames: Option<Lost>,
    /// What each resume read answers, in order; past the end, no record.
    records: Vec<Recorded>,
    frames_asked: usize,
    records_asked: usize,
    /// Dropped after the first frame read, so the batch the window asked for
    /// is no longer the one it holds.
    selection: Option<Arc<Batch>>,
}

#[derive(Clone, Copy)]
enum Lost {
    Partial,
    Disconnected,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Recorded {
    Resume(Resume),
    MissingMethod,
    Refused,
    Lost,
}

impl Read for Fake {
    fn frame(&mut self, _key: &Key, _revision: u64) -> Result<spaceport_backend::FrameData> {
        self.frames_asked += 1;
        self.selection.take();
        match self.frames {
            Some(Lost::Disconnected) => Err(Error::Disconnected),
            Some(Lost::Partial) | None => Err(Error::Truncated),
        }
    }

    fn record(&mut self, _session: &str, _block: &str) -> Result<Resume> {
        self.records_asked += 1;
        let answer = self.records.get(self.records_asked - 1).cloned();
        match answer {
            Some(Recorded::Resume(resume)) => Ok(resume),
            Some(Recorded::MissingMethod) => Err(Error::Control(control::Error::Unsupported)),
            Some(Recorded::Refused) => Err(Error::Control(control::Error::Denied)),
            Some(Recorded::Lost) => Err(Error::Disconnected),
            None => Ok(Resume::Unknown { gap: Gap::NoRecord }),
        }
    }
}

fn screens_batch() -> Batch {
    Batch {
        screens: Some(Target::of(
            4,
            [("s".into(), "a".into()), ("s".into(), "b".into())],
        )),
        resume: None,
    }
}

fn resume_batch(terminals: [&str; 2]) -> Batch {
    Batch {
        screens: None,
        resume: Some(crate::rex::resume::Target {
            session_id: "s".into(),
            label: "web".into(),
            terminals: terminals
                .into_iter()
                .map(|block_id| crate::rex::resume::Terminal {
                    block_id: block_id.into(),
                    label: format!("name-{block_id}"),
                })
                .collect(),
        }),
    }
}

#[test]
fn cancelled_batches_stop_before_reading_the_next_pane() {
    let request = Arc::new(screens_batch());
    let mut source = Fake {
        selection: Some(request.clone()),
        ..Fake::default()
    };
    let result = collect(&request, &mut source);
    assert!(matches!(result, Ok(None)));
    assert_eq!(source.frames_asked, 1);
}

#[test]
fn oversize_does_not_mask_a_later_transport_error() {
    let request = Arc::new(screens_batch());
    let _held = Arc::clone(&request);
    let mut source = Fake {
        frames: Some(Lost::Disconnected),
        ..Fake::default()
    };
    let result = collect(&request, &mut source);
    assert!(matches!(result, Err(Error::Disconnected)));
    let mut source = Fake {
        frames: Some(Lost::Partial),
        ..Fake::default()
    };
    let result = collect(&request, &mut source);
    let answer = result
        .ok()
        .flatten()
        .unwrap_or_else(|| panic!("the batch answers"));
    assert_eq!(
        answer
            .screens
            .map_or(0, |screens| screens.unavailable.len()),
        2
    );
    assert_eq!(source.frames_asked, 2);
}

#[test]
fn a_resume_only_batch_reads_records_and_no_screens() {
    let request = Arc::new(resume_batch(["b-4f2a", "b-9c31"]));
    let _held = Arc::clone(&request);
    let mut source = Fake {
        records: vec![
            Recorded::Resume(Resume::Expected {
                program: "claude".into(),
            }),
            Recorded::Resume(Resume::Shell {
                program: "vim".into(),
                reason: spaceport_backend::resume::Reason::Untrusted,
            }),
        ],
        ..Fake::default()
    };
    let answer = collect(&request, &mut source)
        .ok()
        .flatten()
        .and_then(|answer| answer.resume)
        .unwrap_or_else(|| panic!("the batch answers a report"));
    assert_eq!(source.frames_asked, 0);
    assert_eq!(source.records_asked, 2);
    assert_eq!(answer.session_id, "s");
    assert_eq!(answer.label, "web");
    let summary: Vec<(&str, &str, String)> = answer
        .terminals
        .iter()
        .map(|terminal| {
            (
                terminal.block_id.as_str(),
                terminal.label.as_deref().unwrap_or_default(),
                crate::rex::resume::state(&terminal.resume),
            )
        })
        .collect();
    assert_eq!(
        summary,
        [
            (
                "b-4f2a",
                "name-b-4f2a",
                crate::rex::resume::state(&Resume::Expected {
                    program: "claude".into()
                })
            ),
            (
                "b-9c31",
                "name-b-9c31",
                crate::rex::resume::state(&Resume::Shell {
                    program: "vim".into(),
                    reason: spaceport_backend::resume::Reason::Untrusted
                })
            ),
        ]
    );
    assert_eq!(answer.counts().expected, 1);
    assert_eq!(answer.counts().shell, 1);
    assert_eq!(answer.counts().unknown, 0);
}

#[test]
fn a_server_without_the_method_reads_every_terminal_as_unknown() {
    let request = Arc::new(resume_batch(["b-4f2a", "b-9c31"]));
    let _held = Arc::clone(&request);
    let mut source = Fake {
        records: vec![
            Recorded::MissingMethod,
            Recorded::Resume(Resume::Expected {
                program: "claude".into(),
            }),
        ],
        ..Fake::default()
    };
    let answer = collect(&request, &mut source)
        .ok()
        .flatten()
        .and_then(|answer| answer.resume)
        .unwrap_or_else(|| panic!("the batch answers a report"));
    assert_eq!(answer.terminals.len(), 2);
    for terminal in &answer.terminals {
        assert_eq!(terminal.resume, Resume::Unknown { gap: Gap::NoMethod });
    }
    // The method is asked for once: the answer holds for every terminal.
    assert_eq!(source.records_asked, 1);
}

#[test]
fn a_refused_or_malformed_record_is_unknown_and_the_channel_stands() {
    let request = Arc::new(resume_batch(["b-4f2a", "b-9c31"]));
    let _held = Arc::clone(&request);
    let mut source = Fake {
        records: vec![
            Recorded::Refused,
            Recorded::Resume(Resume::Unknown {
                gap: Gap::ReadFailed,
            }),
        ],
        ..Fake::default()
    };
    let answer = collect(&request, &mut source)
        .ok()
        .flatten()
        .and_then(|answer| answer.resume)
        .unwrap_or_else(|| panic!("the batch answers a report"));
    for terminal in &answer.terminals {
        assert_eq!(
            terminal.resume,
            Resume::Unknown {
                gap: Gap::ReadFailed
            }
        );
    }
    assert_eq!(source.records_asked, 2);
}

#[test]
fn a_lost_connection_ends_the_batch_rather_than_answering_unknown() {
    let request = Arc::new(resume_batch(["b-4f2a", "b-9c31"]));
    let _held = Arc::clone(&request);
    let mut source = Fake {
        records: vec![Recorded::Lost],
        ..Fake::default()
    };
    assert!(matches!(
        collect(&request, &mut source),
        Err(Error::Disconnected)
    ));
    assert_eq!(source.records_asked, 1);
}

#[test]
fn a_batch_with_nothing_to_read_asks_for_nothing() {
    assert!(!Batch::default().wanted());
    assert!(screens_batch().wanted());
    assert!(resume_batch(["b-4f2a", "b-9c31"]).wanted());
}

#[gpui::test]
fn a_failed_export_never_leaves_ready_samples_behind(cx: &mut gpui::TestAppContext) {
    cx.update(|cx| {
        let mut monitor = Monitor::alongside_herdr();
        monitor.device = Some("fixture".into());
        monitor.session.set_health(Health::Connecting);
        monitor.screens.health = Some(Health::Connecting);
        monitor.register(cx);
        assert!(interrupted(Some("fixture"), &Error::Disconnected, cx).is_none());
        assert_eq!(Monitor::current(cx).screens.health, Some(Health::Error));

        let monitor = Monitor::current_mut(cx);
        let sample = crate::rex::tests::spaces::workspace_sample();
        let Ok(pin) = control::Pin::decode(sample.roster.to_string().as_bytes()) else {
            panic!("bad fixture")
        };
        monitor.accept_input(pin);
        monitor.publish(sample);
        monitor.screens.blank.insert(("s".into(), "a".into()));
        assert!(interrupted(Some("fixture"), &Error::Disconnected, cx).is_some());
        let screens = &Monitor::current(cx).screens;
        assert_eq!(screens.health, Some(Health::Connecting));
        assert!(screens.blank.is_empty());
    });
}

#[gpui::test]
fn losing_sample_stream_does_not_disable_live_workspace_selection(cx: &mut gpui::TestAppContext) {
    cx.update(|cx| {
        let mut monitor = Monitor::alongside_herdr();
        monitor.device = Some("fixture".into());
        monitor.publish(crate::rex::tests::sample());
        monitor.register(cx);
        failed(Some("fixture"), cx);
        let monitor = Monitor::current_mut(cx);
        assert!(monitor.screens.health == Some(Health::Error));
        assert!(monitor.select(&("s".into(), "b".into()), crate::rex::tests::surface()));
        assert!(monitor.session.health() == Health::Live);
        monitor.fail(Failure::Unreachable);
        assert!(!monitor.select(&("s".into(), "a".into()), crate::rex::tests::surface()));
    })
}

mod stall;

#[test]
fn a_missing_method_leaves_the_frames_it_sampled_alone() {
    let mut batch = screens_batch();
    batch.resume = resume_batch(["b-4f2a", "b-9c31"]).resume;
    let request = Arc::new(batch);
    let _held = Arc::clone(&request);
    let mut source = Fake {
        records: vec![Recorded::MissingMethod],
        ..Fake::default()
    };
    let answer = collect(&request, &mut source)
        .ok()
        .flatten()
        .unwrap_or_else(|| panic!("the batch answers"));
    // The panes were still sampled and the report still names every terminal.
    assert_eq!(
        answer
            .screens
            .map_or(0, |screens| screens.unavailable.len()),
        2
    );
    let report = answer
        .resume
        .unwrap_or_else(|| panic!("the batch answers a report"));
    assert_eq!(report.terminals.len(), 2);
    assert!(
        report
            .terminals
            .iter()
            .all(|terminal| terminal.resume == Resume::Unknown { gap: Gap::NoMethod })
    );
}
