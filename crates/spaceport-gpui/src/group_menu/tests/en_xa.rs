//! The `en-XA` leak test (`crate::i18n::leak_tests`) for a group's "…"
//! menu: it draws only translated messages, except for product and agent
//! names, ports, the keys bound to its rows, and an unavailable chat's
//! error Display.
use super::*;
use crate::i18n::leak_tests::{assert_translated, under_en_xa};

#[test]
fn the_group_menu_shows_only_messages_under_en_xa() {
    under_en_xa("group menu en-XA leak", |cx, recorder| {
        let (view, cx) = window(cx);
        open_pages(&view, cx, 2);
        let group = groups(&view, cx)[0];
        draw(cx);
        recorder.take();
        cx.update(|window, cx| {
            view.update(cx, |view, cx| {
                view.open_group_menu(group, Point::default(), window, cx)
            })
        });
        draw(cx);
        let data = cx.update(|_, cx| {
            let view = view.read(cx);
            let rows = view
                .group_actions(group, cx)
                .into_iter()
                .flat_map(|action| match action {
                    Action::NewTerminal {
                        machine: Some(name),
                        ..
                    } => vec![name],
                    Action::Chat { .. } => vec![action.label().into()],
                    Action::ChatUnavailable(reason) => vec![reason],
                    Action::Port { process, link, .. } => vec![link.label(), process],
                    _ => Vec::new(),
                });
            rows.collect::<Vec<String>>()
        });
        assert_translated("Group menu", &recorder.take(), &data);
    });
}
