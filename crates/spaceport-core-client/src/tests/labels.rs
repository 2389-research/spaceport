use super::{connected, terminal};
use crate::CoreBackend;
use serde_json::json;
use spaceport_backend::{Spawn, TerminalId};
use std::{collections::BTreeMap, thread};

#[test]
fn a_spawn_sends_its_labels_and_reads_them_back() {
    let (core, mut mock) = connected();
    let backend = CoreBackend::new(core, 1000);
    let spawn = Spawn {
        argv: vec!["herdr-acp".into(), "codex".into()],
        env: vec![("HERDR_ACP_ENDPOINT".into(), "ab".repeat(16))],
        labels: BTreeMap::from([("acp".into(), "ab".repeat(16))]),
        ..Spawn::default()
    };
    let info = thread::scope(|scope| {
        let run = scope.spawn(|| backend.spawn(&spawn));
        let request = mock.request();
        assert_eq!(request["method"], "terminal.run");
        assert_eq!(request["params"]["labels"], json!({"acp": "ab".repeat(16)}));
        assert_eq!(
            request["params"]["env"],
            json!({"HERDR_ACP_ENDPOINT": "ab".repeat(16)})
        );
        let mut made = terminal("t4");
        made["labels"] = request["params"]["labels"].clone();
        mock.answer(&request, made);
        run.join().unwrap()
    })
    .unwrap();
    assert_eq!(info.labels.get("acp"), Some(&"ab".repeat(16)));
}

#[test]
fn a_spawn_without_labels_sends_none() {
    let (core, mut mock) = connected();
    let backend = CoreBackend::new(core, 1000);
    let info = thread::scope(|scope| {
        let run = scope.spawn(|| backend.spawn(&Spawn::default()));
        let request = mock.request();
        assert!(request["params"].get("labels").is_none());
        mock.answer(&request, terminal("t5"));
        run.join().unwrap()
    })
    .unwrap();
    assert!(info.labels.is_empty());
}

#[test]
fn a_spawn_preserves_the_core_machine_target() {
    let (core, mut mock) = connected();
    let backend = CoreBackend::new(core, 1000);
    let spawn = Spawn {
        machine: Some("lab".into()),
        ..Spawn::default()
    };
    let info = thread::scope(|scope| {
        let run = scope.spawn(|| backend.spawn(&spawn));
        let request = mock.request();
        assert_eq!(request["method"], "terminal.run");
        assert_eq!(request["params"]["on"], "lab");
        mock.answer(&request, terminal("lab/t6"));
        run.join().unwrap()
    })
    .unwrap();
    assert_eq!(info.id.as_str(), "lab/t6");
}

#[test]
fn a_rename_labels_the_terminal_and_reads_the_name_back() {
    let (core, mut mock) = connected();
    let backend = CoreBackend::new(core, 1000);
    let labels = BTreeMap::from([("spaceport.name".to_owned(), "build".to_owned())]);
    let info = thread::scope(|scope| {
        let run = scope.spawn(|| backend.label(&TerminalId::new("t7").unwrap(), &labels));
        let request = mock.request();
        assert_eq!(request["method"], "terminal.label");
        assert_eq!(request["params"]["terminal"], "t7");
        assert_eq!(
            request["params"]["labels"],
            json!({"spaceport.name": "build"})
        );
        let mut named = terminal("t7");
        named["labels"] = request["params"]["labels"].clone();
        mock.answer(&request, named);
        run.join().unwrap()
    })
    .unwrap();
    assert_eq!(info.labels.get("spaceport.name"), Some(&"build".to_owned()));
}
