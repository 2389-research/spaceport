// ABOUTME: Check what the window says after an end answers.
// ABOUTME: Map every settled receipt to its own notice without asking Rex again.
use super::*;
use crate::{i18n::fl, rex::tests::spaces::workspace_pin};

#[gpui::test]
fn an_end_flash_names_what_became_of_it(cx: &mut gpui::TestAppContext) {
    let (view, cx) = cx.add_window_view(|window, cx| {
        rex_device().register(cx);
        cx.set_global(RexDevices::default());
        crate::sidebar::layout_tests::fixture_window(window, cx)
    });
    cx.update(|_window, cx| {
        view.update(cx, |view, cx| {
            let cases: [(Result<Applied, Receipt>, String); 5] = [
                (
                    Ok(Applied::Ended("s".into())),
                    fl!("sidebar-rex-end-applied"),
                ),
                (Err(Receipt::NeedsReview), fl!("sidebar-rex-end-unknown")),
                (
                    Err(Receipt::Unconfirmed("s".into())),
                    fl!("sidebar-rex-end-unknown"),
                ),
                (Err(Receipt::Rejected), fl!("sidebar-rex-end-refused")),
                (Err(Receipt::Undispatched), fl!("sidebar-rex-end-reconnect")),
            ];
            for (result, expected) in cases {
                let Some(ticket) = Monitor::current_mut(cx).session.begin(Intent::record_end(
                    "-fixture".into(),
                    workspace_pin(),
                    "s".into(),
                    std::iter::empty(),
                )) else {
                    panic!("a live device holds one request")
                };
                view.finish_rex_end(Some("-fixture"), &ticket, &result, cx);
                let Some((flash, _)) = view.flash_shown() else {
                    panic!("the end answer showed no flash")
                };
                assert_eq!(flash.text.as_ref(), expected.as_str(), "{result:?}");
                assert!(Monitor::current(cx).operation().ticket().is_none());
            }
        });
    });
}
