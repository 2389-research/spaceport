// ABOUTME: Checks that a saved-device edit whose CLI missed its deadline reads
// ABOUTME: as an unknown outcome, and that a reported failure keeps its words.
use super::*;
use spaceport_i18n::{Locale, Localize, Pseudo};
use spaceport_remote::setup::Error;

/// The error a removal that ran past its deadline leaves.
fn remove_timed_out() -> crate::Error {
    spaceport_remote::Error::from(Error::RemoveTimeout).into()
}

/// The error a rename that ran past its deadline leaves.
fn rename_timed_out() -> crate::Error {
    spaceport_remote::Error::from(Error::RenameTimeout).into()
}

fn plain(text: &str) -> String {
    text.replace(['\u{2068}', '\u{2069}'], "")
}

/// A missed deadline reads in the reader's language, from the message the
/// error names rather than its own Display text.
#[gpui::test]
fn a_removal_that_timed_out_says_it_may_still_finish(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(fixture_window);
    // A pseudo-locale tells the catalog's words from the error's own.
    crate::i18n::show(&Pseudo::Accented.locale());
    cx.update(|_, cx| {
        view.update(cx, |view, cx| {
            add_host(view);
            // As confirming does: the dialog is gone, the device marked.
            view.menu.removing_devices.insert(HOST.into());
            view.device_removed(HOST, "m5max-ms", Err(remove_timed_out()), cx);
            // The device may be gone or still saved, so nothing pulses and
            // the notice does not call it a failure.
            assert!(view.menu.removing_devices.is_empty());
            let said = view.notices.text().map(plain);
            assert_eq!(said, Some(plain(&Error::RemoveTimeout.localize())));
            assert_ne!(said, Some(Error::RemoveTimeout.to_string()));
        });
    });
    crate::i18n::show(&Locale::FALLBACK);
}

#[gpui::test]
fn a_removal_that_failed_keeps_its_failure_words(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(fixture_window);
    cx.update(|_, cx| {
        view.update(cx, |view, cx| {
            add_host(view);
            view.menu.removing_devices.insert(HOST.into());
            view.device_removed(HOST, "m5max-ms", Err(Error::Busy.into()), cx);
            assert!(view.menu.removing_devices.is_empty());
            assert_eq!(
                view.notices.text().map(plain),
                Some(format!("Remove m5max-ms: {}", Error::Busy))
            );
        });
    });
}

#[gpui::test]
fn a_rename_that_timed_out_says_it_may_still_finish(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(|window, cx| {
        crate::bind_keys(cx);
        let mut view = fixture_window(window, cx);
        add_host(&mut view);
        view
    });
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.open_host_menu(HOST, point(px(10.), px(10.)), window, cx);
            view.activate_host_menu(Action::Rename, window, cx);
            view.menu.host.as_mut().unwrap().rename.began();
        });
    });
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.device_renamed(HOST, Err(rename_timed_out()), window, cx);
        });
        view.read_with(cx, |view, _| {
            // The form stays open, with the write it began finished, and says
            // the outcome is unknown rather than failed.
            assert_eq!(view.menu.page, Some(Page::RenameDevice));
            assert!(!host(view).rename.writing());
            assert_eq!(
                host(view).error.as_deref(),
                Some(Error::RenameTimeout.to_string().as_str())
            );
        });
    });
}
