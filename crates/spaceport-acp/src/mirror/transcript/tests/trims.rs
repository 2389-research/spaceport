use super::*;

/// A Claude log of `count` messages, with a tool call first and that call's
/// result last, so a cut takes the card the result names.
fn call_and_result(count: usize) -> Vec<u8> {
    let mut records = vec![json!({"type":"assistant","uuid":"a0","message":{"content":[
        {"type":"tool_use","id":"t0","name":"Read","input":{"file_path":"/work/in"}}
    ]}})];
    records.extend((0..count).map(|index| {
        json!({"type":"user","uuid":format!("u{index}"),"message":{"content":format!("message {index}")}})
    }));
    records.push(json!({"type":"user","uuid":"r0","message":{"content":[
        {"type":"tool_result","tool_use_id":"t0","content":[{"type":"text","text":"RESULT"}]}
    ]}}));
    lines(&records)
}

#[test]
fn a_mirrored_transcript_at_every_entry_bound_keeps_its_newest_entries() {
    for count in [0, 1, MAX_ENTRIES - 2, MAX_ENTRIES - 1, MAX_ENTRIES] {
        let transcript = parse(TranscriptAgent::Claude, &call_and_result(count), 0);
        // The card and one entry per message: the result fills the card.
        let entries = count + 1;
        assert_eq!(
            transcript.entries.len(),
            entries.min(MAX_ENTRIES),
            "{count} messages"
        );
        assert_eq!(transcript.truncated, entries > MAX_ENTRIES, "{count}");
        assert_eq!(keep_from(&transcript.entries), 0, "{count}");
        assert!(
            transcript
                .entries
                .windows(2)
                .all(|pair| pair[0].id < pair[1].id),
            "{count}"
        );
        // The message just read is the one kept, whichever side of the bound.
        if count > 0 {
            assert_eq!(
                transcript
                    .entries
                    .last()
                    .and_then(|entry| entry.kind.text()),
                Some(format!("message {}", count - 1).as_str()),
                "{count}"
            );
        }
    }
}

#[test]
fn a_clipped_calls_later_result_is_never_written_into_another_entry() {
    // One more entry than the bound holds: the card the result names is cut.
    let transcript = parse(TranscriptAgent::Claude, &call_and_result(MAX_ENTRIES), 0);
    assert!(transcript.truncated);
    assert_eq!(transcript.entries.len(), MAX_ENTRIES);
    assert!(
        transcript
            .entries
            .iter()
            .all(|entry| !matches!(entry.kind, EntryKind::Tool(_))),
        "the cut card does not come back"
    );
    assert!(
        transcript.entries.iter().all(|entry| entry
            .kind
            .text()
            .is_none_or(|text| !text.contains("RESULT"))),
        "the result of a cut card is not another entry's words"
    );
}

#[test]
fn a_card_the_bound_kept_still_takes_its_later_result() {
    let transcript = parse(
        TranscriptAgent::Claude,
        &call_and_result(MAX_ENTRIES - 1),
        0,
    );
    assert_eq!(transcript.entries.len(), MAX_ENTRIES);
    let EntryKind::Tool(tool) = &transcript.entries[0].kind else {
        panic!("the card is kept at the bound");
    };
    assert_eq!(tool.status, ToolStatus::Completed);
    assert_eq!(
        tool.content.last(),
        Some(&ToolContent::Text {
            text: "RESULT".into()
        })
    );
}

#[test]
fn repeated_reads_across_the_bound_keep_the_newest_entries() {
    let mut file = tempfile::NamedTempFile::new().unwrap();
    let mut source = Source::new(file.path().to_owned(), TranscriptAgent::Claude);
    let mut last = EntryId(0);
    for round in 0..3 {
        let records = (0..MAX_ENTRIES / 2 + 1)
            .map(|index| {
                json!({"type":"user","uuid":format!("u{round}-{index}"),
                    "message":{"content":format!("message {round} {index}")}})
            })
            .collect::<Vec<_>>();
        std::io::Write::write_all(&mut file, &lines(&records)).unwrap();
        let transcript = source.read().unwrap().unwrap();
        assert!(transcript.entries.len() <= MAX_ENTRIES, "round {round}");
        assert_eq!(keep_from(&transcript.entries), 0, "round {round}");
        assert_eq!(transcript.truncated, round > 0, "round {round}");
        let newest = transcript.entries.last().expect("the newest is kept").id;
        assert!(newest > last, "round {round}: {newest:?} after {last:?}");
        last = newest;
        assert!(
            transcript
                .entries
                .windows(2)
                .all(|pair| pair[0].id < pair[1].id),
            "round {round}"
        );
    }
}
