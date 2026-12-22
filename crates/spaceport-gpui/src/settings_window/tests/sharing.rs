//! Sharing in the Settings window: the switch saves `share_enabled`, the
//! paste field writes a ticket into `share_peers` through the writer the CLI
//! uses, a refusal or a duplicate leaves the file as it was, and Copy puts the
//! whole ticket text on the clipboard.
#![allow(clippy::unwrap_used)]
use super::*;
use crate::config::Config;
use crate::config::preferences::Preference;
use crate::presence::PeersView;
use crate::settings_window::pages::sharing::SharingIo;
use core::prelude::v1::test;
use spaceport_client::LocalNetworkAccess;
use spaceport_control_protocol::presence::{InstanceKey, SigningKey};
use spaceport_settings_window::pages::sharing::Report;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

/// A peer's explicit ticket on loopback, with the endpoint id it names.
fn ticket(port: u16) -> (String, spaceport_constellation::EndpointId) {
    let key = SigningKey::generate().unwrap();
    let id = spaceport_constellation::EndpointId::from_bytes(key.instance().as_bytes()).unwrap();
    let address =
        spaceport_constellation::EndpointAddr::new(id).with_ip_addr(([127, 0, 0, 1], port).into());
    (spaceport_constellation::ticket_text(&address), id)
}

/// A peer snapshot the page draws: sharing on or off, with this launch's
/// ticket when one is bound.
fn peers(sharing: bool, ticket: Option<&str>) -> PeersView {
    PeersView {
        sharing,
        instance: InstanceKey::from_bytes([7; 32]),
        ticket: ticket.map(str::to_owned),
        connectivity: LocalNetworkAccess::Allowed,
        claims: Vec::new(),
        lapsed: Vec::new(),
        unreachable: 0,
        unreadable: 0,
        skipped: 0,
    }
}

/// A Settings window on the Sharing page, drawing `snapshot`.
fn settings<'a>(
    cx: &'a mut TestAppContext,
    snapshot: PeersView,
) -> (Entity<SettingsWindow>, &'a mut VisualTestContext) {
    let (view, cx) = cx.add_window_view(move |window, cx| {
        let mut view = skill_fixture(window, cx);
        view.section = Section::Sharing;
        view.sharing.view = Some(snapshot);
        view.open_sharing(cx);
        view
    });
    cx.simulate_resize(size(px(960.), px(1400.)));
    (view, cx)
}

fn draw(cx: &mut VisualTestContext) {
    cx.update(|window, cx| crate::sidebar::layout_tests::full_draw(window, cx).clear(cx));
}

fn click(cx: &mut VisualTestContext, selector: &'static str) {
    let point = cx
        .debug_bounds(selector)
        .unwrap_or_else(|| panic!("missing {selector}"))
        .center();
    cx.simulate_click(point, Default::default());
    cx.run_until_parked();
}

/// The window's paste field, holding `text` as a paste does.
fn paste(view: &Entity<SettingsWindow>, cx: &mut VisualTestContext, text: &str) {
    let input = view.read_with(cx, |view, _| view.sharing.input.clone().unwrap());
    cx.update(|_, cx| {
        input.update(cx, |input, cx| input.set_text_selected(text, cx));
    });
    cx.run_until_parked();
}

/// A window's writer seam over `config`: the real shared writer, on a test's
/// own files, and a load that leaves the window's config alone.
fn io_over(config: PathBuf, daemon: PathBuf) -> SharingIo {
    SharingIo {
        write: Arc::new(move |ticket| {
            crate::control::add_peer_at(&config, &daemon, &ticket).map(drop)
        }),
        load: Arc::new(skill_load),
    }
}

/// The switch saves `share_enabled` through the window's preference path, in
/// both directions.
#[gpui::test]
fn the_switch_saves_the_share_flag(cx: &mut TestAppContext) {
    let (view, cx) = settings(cx, peers(false, None));
    let edits = Arc::new(Mutex::new(Vec::new()));
    let captured = edits.clone();
    view.update(cx, |view, _| {
        view.controls.preference_io = Some(controls::preferences::PreferenceIo::recording(
            move |edit| captured.lock().unwrap().push(edit),
        ));
    });
    draw(cx);
    assert!(
        cx.debug_bounds("sharing-peers").is_none(),
        "off reads no peer"
    );
    click(cx, "sharing-enabled-toggle");
    assert_eq!(
        edits.lock().unwrap().last(),
        Some(&Preference::ShareEnabled(true))
    );

    view.update(cx, |view, cx| {
        view.sharing.view = Some(peers(true, None));
        cx.notify();
    });
    draw(cx);
    assert!(cx.debug_bounds("sharing-peers").is_some());
    click(cx, "sharing-enabled-toggle");
    assert_eq!(
        edits.lock().unwrap().last(),
        Some(&Preference::ShareEnabled(false))
    );
}

/// Adding a valid ticket writes it into `share_peers` and clears the field it
/// was typed in.
#[gpui::test]
fn adding_a_ticket_writes_share_peers_and_clears_the_field(cx: &mut TestAppContext) {
    let temp = tempfile::tempdir().unwrap();
    let config = temp.path().join("config.toml");
    let daemon = temp.path().join("absent.toml");
    let (view, cx) = settings(cx, peers(true, None));
    let (text, _) = ticket(4100);
    let io = io_over(config.clone(), daemon);
    view.update(cx, |view, _| view.sharing.io = Some(io));
    paste(&view, cx, &text);
    view.update(cx, |view, cx| view.answer_sharing(Report::AddPeer, cx));
    cx.run_until_parked();

    let local = config.with_extension("local.toml");
    let saved = Config::parse(&std::fs::read_to_string(&local).unwrap()).unwrap();
    assert_eq!(saved.share_peers, [text]);
    view.read_with(cx, |view, cx| {
        assert!(view.sharing.refused.is_none());
        assert_eq!(view.sharing.paste, "");
        assert_eq!(view.sharing.input.as_ref().unwrap().read(cx).text(), "");
    });
}

/// A ticket that does not parse is refused beside the field, leaves the
/// settings file alone, and is never written.
#[gpui::test]
fn a_malformed_ticket_is_refused_and_the_file_left_alone(cx: &mut TestAppContext) {
    let temp = tempfile::tempdir().unwrap();
    let config = temp.path().join("config.toml");
    let daemon = temp.path().join("absent.toml");
    let writes = Arc::new(Mutex::new(Vec::new()));
    let recorded = writes.clone();
    let (view, cx) = settings(cx, peers(true, None));
    let io = io_over(config.clone(), daemon);
    view.update(cx, |view, _| {
        view.sharing.io = Some(SharingIo {
            write: Arc::new(move |ticket| {
                recorded.lock().unwrap().push(ticket);
                Ok(())
            }),
            load: io.load.clone(),
        });
    });
    paste(&view, cx, "not a ticket");
    view.update(cx, |view, cx| view.answer_sharing(Report::AddPeer, cx));
    cx.run_until_parked();

    view.read_with(cx, |view, cx| {
        let refused = view.sharing.refused.clone().unwrap();
        assert!(refused.starts_with("Could not add peer: "), "{refused}");
        assert!(refused.contains("Invalid peer ticket"), "{refused}");
        assert!(view.sharing.saving.is_none());
        assert_eq!(view.sharing.paste, "not a ticket");
        assert_eq!(
            view.sharing.input.as_ref().unwrap().read(cx).text(),
            "not a ticket"
        );
    });
    assert!(writes.lock().unwrap().is_empty(), "nothing was written");
    assert!(!config.exists(), "the settings file was left alone");
}

/// A ticket naming a peer already in `share_peers` is refused by the shared
/// writer and the file keeps the entry it had.
#[gpui::test]
fn a_duplicate_peer_is_refused_and_the_file_kept(cx: &mut TestAppContext) {
    let temp = tempfile::tempdir().unwrap();
    let config = temp.path().join("config.toml");
    let daemon = temp.path().join("absent.toml");
    let (first, id) = ticket(4100);
    crate::control::add_peer_at(&config, &daemon, &first).unwrap();
    let other_address = spaceport_constellation::ticket_text(
        &spaceport_constellation::EndpointAddr::new(id).with_ip_addr(([127, 0, 0, 1], 4999).into()),
    );

    let (view, cx) = settings(cx, peers(true, None));
    let io = io_over(config.clone(), daemon);
    view.update(cx, |view, _| view.sharing.io = Some(io));
    paste(&view, cx, &other_address);
    view.update(cx, |view, cx| view.answer_sharing(Report::AddPeer, cx));
    cx.run_until_parked();

    view.read_with(cx, |view, _| {
        let refused = view.sharing.refused.clone().unwrap();
        assert!(refused.starts_with("Could not add peer: "), "{refused}");
        assert!(refused.contains("already configured"), "{refused}");
        assert_eq!(view.sharing.paste, other_address);
    });
    let local = config.with_extension("local.toml");
    let saved = Config::parse(&std::fs::read_to_string(&local).unwrap()).unwrap();
    assert_eq!(saved.share_peers, [first], "the peer it had is kept");
}

/// Copy puts this launch's whole ticket text on the clipboard, which the row
/// itself shows shortened.
#[gpui::test]
fn copy_puts_the_whole_ticket_on_the_clipboard(cx: &mut TestAppContext) {
    let (text, id) = ticket(4242);
    let (view, cx) = settings(cx, peers(true, Some(&text)));
    draw(cx);
    assert!(cx.debug_bounds("sharing-ticket-copy").is_some());
    view.update(cx, |view, cx| view.answer_sharing(Report::CopyTicket, cx));
    let copied = cx.update(|_, cx| cx.read_from_clipboard().and_then(|item| item.text()));
    assert_eq!(copied, Some(text.clone()));

    let shown = pages::sharing::short_ticket(&text);
    let id = id.to_string();
    assert!(shown.starts_with(&id[..8]), "{shown}");
    assert!(shown.contains("127.0.0.1:4242"), "{shown}");
}

/// A ticket text the codec refuses shows as it came, never cut as if it were
/// a ticket this build could name.
#[test]
fn a_ticket_that_does_not_parse_shows_as_it_came() {
    assert_eq!(pages::sharing::short_ticket("not a ticket"), "not a ticket");
}
